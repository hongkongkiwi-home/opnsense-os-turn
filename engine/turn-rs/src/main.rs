//! turn-rs: lightweight STUN/TURN server for the os-turn OPNsense plugin.
//! Transports: UDP, TURN-over-TCP (RFC 5766), and DTLS (`turns:`).
//!
//! Usage: turn-rs [config-file]   (default /usr/local/etc/turn-rs.conf)

mod auth;
mod config;
mod transport;

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use auth::{Mode, TurnAuth};
use config::Config;
use turn::relay::relay_range::RelayAddressGeneratorRanges;
use turn::server::{config::ConnConfig, config::ServerConfig, Server};
use transport::MultiplexedConn;
use webrtc_util::vnet::net::Net;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/usr/local/etc/turn-rs.conf".to_owned());
    let cfg = Config::load(&path)?;

    let advertised: IpAddr = if cfg.advertised_ip.is_empty() {
        cfg.relay_ip.parse()?
    } else {
        cfg.advertised_ip.parse()?
    };
    let relay_ip = cfg.relay_ip.clone();

    let mode = if cfg.auth_mode == "secret" {
        Mode::Secret
    } else {
        Mode::LongTerm
    };
    let handler: Arc<dyn turn::auth::AuthHandler + Send + Sync> =
        Arc::new(TurnAuth::new(mode, &cfg.static_auth_secret, cfg.user_map()?));

    // Each listener gets its own relay generator instance (the trait object is
    // consumed per ConnConfig).
    let make_generator = || -> Box<dyn turn::relay::RelayAddressGenerator + Send + Sync> {
        Box::new(RelayAddressGeneratorRanges {
            relay_address: advertised,
            address: relay_ip.clone(),
            min_port: cfg.relay_min_port,
            max_port: cfg.relay_max_port,
            max_retries: 10,
            net: Arc::new(Net::new(None)),
        })
    };

    let mut conn_configs: Vec<ConnConfig> = Vec::new();

    // UDP (STUN binding + TURN allocations)
    let udp_addr = format!("{}:{}", cfg.bind_ip, cfg.listening_port);
    let conn = Arc::new(tokio::net::UdpSocket::bind(&udp_addr).await?);
    conn_configs.push(ConnConfig {
        conn,
        relay_addr_generator: make_generator(),
    });
    eprintln!("turn-rs STUN/TURN on {udp_addr}/udp");

    // TURN-over-TCP: framed client streams multiplexed into one packet Conn
    if cfg.tcp_enabled {
        let tcp_addr = format!("{}:{}", cfg.bind_ip, cfg.tcp_port);
        let listener = tokio::net::TcpListener::bind(&tcp_addr).await?;
        let mc = MultiplexedConn::new(listener.local_addr()?);
        tokio::spawn(transport::serve_tcp(listener, mc.clone()));
        conn_configs.push(ConnConfig {
            conn: mc,
            relay_addr_generator: make_generator(),
        });
        eprintln!("turn-rs TURN-over-TCP on {tcp_addr}/tcp");
    }

    // DTLS (turns:): accepted DTLS sessions implement Conn; multiplex the same way
    if cfg.dtls_enabled {
        let cert_pem = std::fs::read_to_string(&cfg.tls_cert)?;
        let key_pem = std::fs::read_to_string(&cfg.tls_key)?;
        let cert = dtls::crypto::Certificate::from_pem(&format!("{cert_pem}\n{key_pem}"))?;
        let dtls_config = dtls::config::Config {
            certificates: vec![cert],
            ..Default::default()
        };
        let dtls_addr = format!("{}:{}", cfg.bind_ip, cfg.dtls_port);
        let listener = dtls::listener::listen(dtls_addr.clone(), dtls_config).await?;
        let local: std::net::SocketAddr = dtls_addr.parse()?;
        let mc = MultiplexedConn::new(local);
        tokio::spawn(transport::serve_dtls(listener, mc.clone()));
        conn_configs.push(ConnConfig {
            conn: mc,
            relay_addr_generator: make_generator(),
        });
        eprintln!("turn-rs TURN/DTLS on {dtls_addr}/udp (turns:)");
    }

    let server = Server::new(ServerConfig {
        conn_configs,
        realm: cfg.realm.clone(),
        auth_handler: handler,
        channel_bind_timeout: Duration::from_secs(0),
        alloc_close_notify: None,
    })
    .await?;

    // NOTE: STUN binding requests (RFC 5389) are answered natively by the
    // TURN crate for every transport (server/request.rs handle_binding_request).
    tokio::signal::ctrl_c().await?;
    server.close().await?;
    eprintln!("turn-rs shutting down");
    Ok(())
}
