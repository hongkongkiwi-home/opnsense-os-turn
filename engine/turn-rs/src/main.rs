//! turn-rs: lightweight UDP STUN/TURN server for the os-turn OPNsense plugin.
//!
//! Usage: turn-rs [config-file]   (default /usr/local/etc/turn-rs.conf)

mod auth;
mod config;

use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use auth::{Mode, TurnAuth};
use config::Config;
use turn::relay::relay_range::RelayAddressGeneratorRanges;
use turn::server::{config::ConnConfig, config::ServerConfig, Server};
use webrtc_util::vnet::net::Net;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/usr/local/etc/turn-rs.conf".to_owned());
    let cfg = Config::load(&path)?;

    let listen_addr = format!("{}:{}", cfg.bind_ip, cfg.listening_port);
    let conn = Arc::new(tokio::net::UdpSocket::bind(&listen_addr).await?);
    eprintln!("turn-rs listening on {}", listen_addr);

    let advertised: IpAddr = if cfg.advertised_ip.is_empty() {
        cfg.relay_ip.parse()?
    } else {
        cfg.advertised_ip.parse()?
    };

    let mode = if cfg.auth_mode == "secret" {
        Mode::Secret
    } else {
        Mode::LongTerm
    };
    let handler: Arc<dyn turn::auth::AuthHandler + Send + Sync> =
        Arc::new(TurnAuth::new(mode, &cfg.static_auth_secret, cfg.user_map()?));

    let server = Server::new(ServerConfig {
        conn_configs: vec![ConnConfig {
            conn,
            relay_addr_generator: Box::new(RelayAddressGeneratorRanges {
                relay_address: advertised,
                address: cfg.relay_ip.clone(),
                min_port: cfg.relay_min_port,
                max_port: cfg.relay_max_port,
                max_retries: 10,
                net: Arc::new(Net::new(None)),
            }),
        }],
        realm: cfg.realm.clone(),
        auth_handler: handler,
        channel_bind_timeout: Duration::from_secs(0),
        alloc_close_notify: None,
    })
    .await?;

    // NOTE: STUN binding requests (RFC 5389) are answered by the TURN crate
    // itself; TURN-over-TCP and DTLS (turns:) are NOT provided by this engine
    // yet -- keep coturn selected if you need those (see NOTES.md).
    tokio::signal::ctrl_c().await?;
    server.close().await?;
    eprintln!("turn-rs shutting down");
    Ok(())
}
