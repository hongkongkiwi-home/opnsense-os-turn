use serde::Deserialize;

/// Engine-agnostic os-turn settings, rendered by the plugin template
/// (src/opnsense/service/templates/OPNsense/Turn/turn-rs.conf) into TOML.
#[derive(Debug, Deserialize)]
pub struct Config {
    /// STUN/TURN listen port (UDP).
    #[serde(default = "default_port")]
    pub listening_port: u16,
    /// Address to bind the listen socket to ("0.0.0.0" for all).
    #[serde(default = "default_bind")]
    pub bind_ip: String,
    /// Interface IP relay sockets are allocated on (required).
    #[serde(default)]
    pub relay_ip: String,
    /// Public IP advertised in relayed candidates; defaults to relay_ip.
    #[serde(default)]
    pub advertised_ip: String,
    #[serde(default = "default_min")]
    pub relay_min_port: u16,
    #[serde(default = "default_max")]
    pub relay_max_port: u16,
    #[serde(default = "default_realm")]
    pub realm: String,
    /// "secret" (time-limited, TURN REST API style) or "longterm".
    #[serde(default = "default_auth")]
    pub auth_mode: String,
    #[serde(default)]
    pub static_auth_secret: String,
    /// Long-term mode users, "user:password" per entry.
    #[serde(default)]
    pub users: Vec<String>,
    /// TURN-over-TCP transport on tcp_port (client<->server over TCP, relays stay UDP).
    #[serde(default = "default_true")]
    pub tcp_enabled: bool,
    #[serde(default = "default_tcp_port")]
    pub tcp_port: u16,
    /// DTLS (turns:) transport on dtls_port; requires tls_cert + tls_key.
    #[serde(default)]
    pub dtls_enabled: bool,
    #[serde(default = "default_dtls_port")]
    pub dtls_port: u16,
    /// Absolute paths to PEM certificate / private key.
    #[serde(default)]
    pub tls_cert: String,
    #[serde(default)]
    pub tls_key: String,
}

fn default_true() -> bool {
    true
}
fn default_tcp_port() -> u16 {
    3478
}
fn default_dtls_port() -> u16 {
    5349
}

fn default_port() -> u16 {
    3478
}
fn default_bind() -> String {
    "0.0.0.0".to_owned()
}
fn default_min() -> u16 {
    49152
}
fn default_max() -> u16 {
    49200
}
fn default_realm() -> String {
    "turn.local".to_owned()
}
fn default_auth() -> String {
    "secret".to_owned()
}

impl Config {
    pub fn load(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
        let raw = std::fs::read_to_string(path)?;
        let cfg: Config = toml::from_str(&raw)?;
        if cfg.auth_mode != "secret" && cfg.auth_mode != "longterm" {
            return Err(format!("auth_mode must be \"secret\" or \"longterm\", got {:?}", cfg.auth_mode).into());
        }
        if cfg.relay_ip.parse::<std::net::IpAddr>().is_err() {
            return Err(format!("relay_ip must be a concrete IP, got {:?}", cfg.relay_ip).into());
        }
        if cfg.relay_min_port > cfg.relay_max_port {
            return Err("relay_min_port must be <= relay_max_port".into());
        }
        if cfg.dtls_enabled && (cfg.tls_cert.is_empty() || cfg.tls_key.is_empty()) {
            return Err("dtls_enabled requires tls_cert and tls_key paths".into());
        }
        Ok(cfg)
    }

    pub fn user_map(&self) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
        let mut out = Vec::new();
        for entry in &self.users {
            let (u, p) = entry
                .split_once(':')
                .ok_or_else(|| format!("users entry {:?} must be user:password", entry))?;
            out.push((u.trim().to_owned(), p.trim().to_owned()));
        }
        Ok(out)
    }
}
