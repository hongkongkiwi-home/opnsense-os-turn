//! Stream-transport adapters: present TCP and DTLS client connections to the
//! turn crate as a single packet-style `Conn` (webrtc-util `Conn`).
//!
//! - TURN-over-TCP (RFC 5766): clients frame STUN messages as
//!   [20-byte header][2-byte msg length][payload] over a TCP stream; each
//!   client's real socket address keys its outbound route.
//! - TURN over DTLS (`turns:`): every accepted DTLS session already implements
//!   `Conn`, so sessions are multiplexed the same way (no extra framing).

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;

use async_trait::async_trait;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;
use webrtc_util::conn::Conn;
use webrtc_util::Error;

/// Routes outbound packets by peer address to the owning client stream/session.
#[derive(Clone)]
enum Outbound {
    /// TURN-over-TCP client write half; frames are written as-is (already framed).
    Tcp(Arc<tokio::sync::Mutex<tokio::net::tcp::OwnedWriteHalf>>),
    /// DTLS session conn (packet-style); written as-is.
    Packet(Arc<dyn Conn + Send + Sync>),
}

/// Bridges a dtls-crate session (newer webrtc-util trait generation) into the
/// webrtc-util 0.10 `Conn` that turn 0.9 speaks. Error types differ across the
/// generations, so every fallible call maps onto `Error::Other`.
struct DtlsBridge(Arc<dyn webrtc_util17::conn::Conn + Send + Sync>);

const BRIDGE: fn(webrtc_util17::Error) -> Error =
    |e| Error::Other(format!("dtls session: {e}"));

#[async_trait]
impl Conn for DtlsBridge {
    async fn connect(&self, addr: SocketAddr) -> Result<(), Error> {
        self.0.connect(addr).await.map_err(BRIDGE)
    }
    async fn recv(&self, buf: &mut [u8]) -> Result<usize, Error> {
        self.0.recv(buf).await.map_err(BRIDGE)
    }
    async fn recv_from(&self, buf: &mut [u8]) -> Result<(usize, SocketAddr), Error> {
        self.0.recv_from(buf).await.map_err(BRIDGE)
    }
    async fn send(&self, buf: &[u8]) -> Result<usize, Error> {
        self.0.send(buf).await.map_err(BRIDGE)
    }
    async fn send_to(&self, buf: &[u8], target: SocketAddr) -> Result<usize, Error> {
        self.0.send_to(buf, target).await.map_err(BRIDGE)
    }
    fn local_addr(&self) -> Result<SocketAddr, Error> {
        self.0.local_addr().map_err(BRIDGE)
    }
    fn remote_addr(&self) -> Option<SocketAddr> {
        self.0.remote_addr()
    }
    async fn close(&self) -> Result<(), Error> {
        self.0.close().await.map_err(BRIDGE)
    }
    fn as_any(&self) -> &(dyn std::any::Any + Send + Sync) {
        self
    }
}

pub struct MultiplexedConn {
    local_addr: SocketAddr,
    inbound_tx: mpsc::Sender<(Vec<u8>, SocketAddr)>,
    inbound_rx: tokio::sync::Mutex<mpsc::Receiver<(Vec<u8>, SocketAddr)>>,
    outbound: std::sync::Mutex<HashMap<SocketAddr, Outbound>>,
}

impl MultiplexedConn {
    pub fn new(local_addr: SocketAddr) -> Arc<MultiplexedConn> {
        let (tx, rx) = mpsc::channel(1024);
        Arc::new(MultiplexedConn {
            local_addr,
            inbound_tx: tx,
            inbound_rx: tokio::sync::Mutex::new(rx),
            outbound: std::sync::Mutex::new(HashMap::new()),
        })
    }

    pub fn register(&self, peer: SocketAddr, target: Outbound) {
        self.outbound.lock().expect("outbound map").insert(peer, target);
    }

    pub fn unregister(&self, peer: &SocketAddr) {
        self.outbound.lock().expect("outbound map").remove(peer);
    }

    pub fn inbound(&self) -> mpsc::Sender<(Vec<u8>, SocketAddr)> {
        self.inbound_tx.clone()
    }

    async fn write_framed(&self, peer: &SocketAddr, buf: &[u8]) -> Result<usize, Error> {
        let target = self
            .outbound
            .lock()
            .expect("outbound map")
            .get(peer)
            .cloned();
        match target {
            Some(Outbound::Tcp(stream)) => {
                let mut s = stream.lock().await;
                s.write_all(buf)
                    .await
                    .map_err(|e| Error::Other(format!("tcp write: {e}")))?;
                Ok(buf.len())
            }
            Some(Outbound::Packet(conn)) => conn.send_to(buf, *peer).await,
            None => Err(Error::Other(format!("no route for client {peer}"))),
        }
    }
}

#[async_trait]
impl Conn for MultiplexedConn {
    async fn connect(&self, _addr: SocketAddr) -> Result<(), Error> {
        Ok(())
    }

    async fn recv(&self, _buf: &mut [u8]) -> Result<usize, Error> {
        Err(Error::Other("recv on multiplexed conn".to_owned()))
    }

    async fn recv_from(&self, buf: &mut [u8]) -> Result<(usize, SocketAddr), Error> {
        let mut rx = self.inbound_rx.lock().await;
        let (data, addr) = rx
            .recv()
            .await
            .ok_or_else(|| Error::Other("inbound closed".to_owned()))?;
        let n = buf.len().min(data.len());
        buf[..n].copy_from_slice(&data[..n]);
        Ok((n, addr))
    }

    async fn send(&self, _buf: &[u8]) -> Result<usize, Error> {
        Err(Error::Other("send on multiplexed conn".to_owned()))
    }

    async fn send_to(&self, buf: &[u8], target: SocketAddr) -> Result<usize, Error> {
        self.write_framed(&target, buf).await
    }

    fn local_addr(&self) -> Result<SocketAddr, Error> {
        Ok(self.local_addr)
    }

    fn remote_addr(&self) -> Option<SocketAddr> {
        None
    }

    async fn close(&self) -> Result<(), Error> {
        Ok(())
    }

    fn as_any(&self) -> &(dyn std::any::Any + Send + Sync) {
        self
    }
}

/// Read one STUN-over-TCP frame: 20-byte header, message length in bytes 2..4.
/// Returns header+payload. Tolerates coalesced frames in the stream buffer.
pub async fn read_frame<R: tokio::io::AsyncRead + Unpin>(
    r: &mut R,
) -> std::io::Result<Option<Vec<u8>>> {
    let mut header = [0u8; 20];
    match r.read_exact(&mut header).await {
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let msg_len = u16::from_be_bytes([header[2], header[3]]) as usize;
    let mut payload = vec![0u8; msg_len];
    r.read_exact(&mut payload).await?;
    let mut frame = header.to_vec();
    frame.extend_from_slice(&payload);
    Ok(Some(frame))
}

/// Accept TCP clients forever, framing their streams into `conn`.
pub async fn serve_tcp(listener: tokio::net::TcpListener, conn: Arc<MultiplexedConn>) {
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(v) => v,
            Err(_) => break,
        };
        tokio::spawn(serve_tcp_client(stream, peer, conn.clone()));
    }
}

/// Serve a single accepted TCP client: register the outbound route, read
/// frames, prune the route on disconnect.
pub async fn serve_tcp_client(
    stream: TcpStream,
    peer: SocketAddr,
    conn: Arc<MultiplexedConn>,
) {
    let (read_half, write_half) = stream.into_split();
    conn.register(peer, Outbound::Tcp(Arc::new(tokio::sync::Mutex::new(write_half))));
    serve_tcp_frames(read_half, peer, &conn).await;
    conn.unregister(&peer);
}

/// Shared framing loop for a byte-stream client (TCP).
pub async fn serve_tcp_frames<R: tokio::io::AsyncRead + Unpin>(
    mut reader: R,
    peer: SocketAddr,
    conn: &Arc<MultiplexedConn>,
) {
    let inbound = conn.inbound();
    loop {
        match read_frame(&mut reader).await {
            Ok(Some(frame)) => {
                if inbound.send((frame, peer)).await.is_err() {
                    break;
                }
            }
            Ok(None) => break, // client closed
            Err(_) => break,   // read error
        }
    }
}

/// Accept DTLS sessions forever, multiplexing them into `conn`.
pub async fn serve_dtls<L>(listener: L, conn: Arc<MultiplexedConn>)
where
    L: webrtc_util17::conn::Listener + Send + Sync + 'static,
{
    loop {
        let (session, raddr) = match listener.accept().await {
            Ok(v) => v,
            Err(_) => break,
        };
        conn.register(raddr, Outbound::Packet(Arc::new(DtlsBridge(session.clone()))));
        let inbound = conn.inbound();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 65535];
            loop {
                match session.recv_from(&mut buf).await {
                    Ok((n, _)) => {
                        if inbound.send((buf[..n].to_vec(), raddr)).await.is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn frame_reader_reassembles_split_writes() {
        let mut pkt = [0u8; 20 + 24]; // header + 24-byte message
        pkt[2] = 0;
        pkt[3] = 24;
        let (mut client, mut server) = tokio::io::duplex(64);
        client.write_all(&pkt[..10]).await.unwrap();
        let task = tokio::spawn(async move { read_frame(&mut server).await });
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        client.write_all(&pkt[10..]).await.unwrap();
        let got = task.await.unwrap().unwrap().unwrap();
        assert_eq!(got, pkt);
    }

    #[tokio::test]
    async fn frame_reader_returns_none_on_close() {
        let (mut client, mut server) = tokio::io::duplex(64);
        client.shutdown().await.unwrap();
        assert!(read_frame(&mut server).await.unwrap().is_none());
    }

    struct RecordingConn(std::sync::Mutex<Vec<Vec<u8>>>);
    #[async_trait]
    impl Conn for RecordingConn {
        async fn connect(&self, _: SocketAddr) -> Result<(), Error> { Ok(()) }
        async fn recv(&self, _: &mut [u8]) -> Result<usize, Error> { Err(Error::Other("x".into())) }
        async fn recv_from(&self, _: &mut [u8]) -> Result<(usize, SocketAddr), Error> {
            Err(Error::Other("x".into()))
        }
        async fn send(&self, _: &[u8]) -> Result<usize, Error> { Err(Error::Other("x".into())) }
        async fn send_to(&self, buf: &[u8], _t: SocketAddr) -> Result<usize, Error> {
            self.0.lock().unwrap().push(buf.to_vec());
            Ok(buf.len())
        }
        fn local_addr(&self) -> Result<SocketAddr, Error> { Ok("127.0.0.1:1".parse().unwrap()) }
        fn remote_addr(&self) -> Option<SocketAddr> { None }
        async fn close(&self) -> Result<(), Error> { Ok(()) }
        fn as_any(&self) -> &(dyn std::any::Any + Send + Sync) { self }
    }

    #[tokio::test]
    async fn multiplexed_routes_by_peer() {
        let mc = MultiplexedConn::new("127.0.0.1:3478".parse().unwrap());
        let rec = Arc::new(RecordingConn(std::sync::Mutex::new(vec![])));
        let a: SocketAddr = "10.0.0.1:5000".parse().unwrap();
        let b: SocketAddr = "10.0.0.2:5000".parse().unwrap();
        mc.register(a, Outbound::Packet(rec.clone()));
        mc.register(b, Outbound::Packet(rec.clone()));

        let pkt = vec![0u8; 20];
        mc.send_to(&pkt, b).await.unwrap();
        mc.send_to(&pkt, a).await.unwrap();
        let sent = rec.0.lock().unwrap();
        assert_eq!(sent.len(), 2);

        let unknown: SocketAddr = "10.0.0.3:1".parse().unwrap();
        assert!(mc.send_to(&pkt, unknown).await.is_err());
    }

    #[tokio::test]
    async fn multiplexed_recv_from_delivers_inbound() {
        let mc = MultiplexedConn::new("127.0.0.1:3478".parse().unwrap());
        let inbound = mc.inbound();
        let peer: SocketAddr = "10.0.0.9:7777".parse().unwrap();
        inbound.send((vec![1, 2, 3], peer)).await.unwrap();
        let mut buf = [0u8; 16];
        let (n, got_peer) = mc.recv_from(&mut buf).await.unwrap();
        assert_eq!(n, 3);
        assert_eq!(got_peer, peer);
        assert_eq!(&buf[..n], &[1, 2, 3]);
    }
}
