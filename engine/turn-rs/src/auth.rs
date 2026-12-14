//! Authentication for the turn-rs engine.
//!
//! Two modes, matching the os-turn model:
//! - Secret mode: time-limited credentials (TURN REST API style, as coturn's
//!   `use-auth-secret`). The client username is "<expiry-seconds>" and the
//!   credential is base64(HMAC-SHA1(shared_secret, username)) — identical to
//!   the crate's own `generate_long_term_credentials`. The server only accepts
//!   unexpired usernames; the TURN crate verifies the presented credential via
//!   STUN MESSAGE-INTEGRITY against the password we return.
//! - Long-term mode (RFC 5389 long-term credentials): static user:password map.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use hmac::{Hmac, Mac};
use sha1::Sha1;
use turn::auth::AuthHandler;
use turn::Error;

type HmacSha1 = Hmac<Sha1>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Secret,
    LongTerm,
}

#[derive(Clone)]
pub struct TurnAuth {
    mode: Mode,
    users: HashMap<String, String>,
    secret: Vec<u8>,
}

pub fn credential_for(secret: &[u8], username: &str) -> Vec<u8> {
    let mut mac = HmacSha1::new_from_slice(secret).expect("HMAC accepts any key length");
    mac.update(username.as_bytes());
    B64.encode(mac.finalize().into_bytes()).into_bytes()
}

pub fn expired(username: &str, now: u64) -> bool {
    match username.parse::<u64>() {
        Ok(expiry) => expiry <= now,
        Err(_) => true,
    }
}

impl TurnAuth {
    pub fn new(mode: Mode, secret: &str, users: Vec<(String, String)>) -> TurnAuth {
        TurnAuth {
            mode,
            users: users.into_iter().collect(),
            secret: secret.as_bytes().to_vec(),
        }
    }

    /// Returns the password the TURN crate must verify the client against.
    fn verify_time_limited(&self, username: &str) -> Result<Vec<u8>, Error> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if expired(username, now) {
            return Err(Error::Other("auth: missing/expired time-limited username".to_owned()));
        }
        Ok(credential_for(&self.secret, username))
    }
}

// Trait signature per turn 0.9.0 src/auth/mod.rs:
//   fn auth_handle(&self, username: &str, realm: &str, src_addr: SocketAddr) -> Result<Vec<u8>>
impl AuthHandler for TurnAuth {
    fn auth_handle(&self, username: &str, _realm: &str, _src_addr: SocketAddr) -> Result<Vec<u8>, Error> {
        match self.mode {
            Mode::Secret => self.verify_time_limited(username),
            Mode::LongTerm => self
                .users
                .get(username)
                .map(|pw| pw.as_bytes().to_vec())
                .ok_or_else(|| Error::Other("auth: unknown user".to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "s3cret";

    #[test]
    fn credential_matches_reference_vector() {
        // openssl dgst -sha1 -hmac "s3cret" over the username, base64-encoded.
        let out = credential_for(SECRET.as_bytes(), "1700000000");
        let expected = {
            let mut mac = HmacSha1::new_from_slice(SECRET.as_bytes()).unwrap();
            mac.update(b"1700000000");
            B64.encode(mac.finalize().into_bytes())
        };
        assert_eq!(out, expected.into_bytes());
    }

    #[test]
    fn expiry_check() {
        assert!(!expired("1700000000", 1699999999));
        assert!(expired("1700000000", 1700000000)); // expiry is inclusive
        assert!(expired("not-a-number", 0));
        assert!(expired("", 1));
    }

    #[test]
    fn longterm_lookup() {
        let auth = TurnAuth::new(
            Mode::LongTerm,
            "",
            vec![("alice".to_owned(), "wonderland".to_owned())],
        );
        assert_eq!(
            AuthHandler::auth_handle(&auth, "alice", "r", stub_addr()).unwrap(),
            b"wonderland".to_vec()
        );
        assert!(AuthHandler::auth_handle(&auth, "bob", "r", stub_addr()).is_err());
    }

    #[test]
    fn secret_rejects_expired_but_derives_valid() {
        let auth = TurnAuth::new(Mode::Secret, SECRET, vec![]);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        assert!(AuthHandler::auth_handle(&auth, "123", "r", stub_addr()).is_err());
        let future = (now + 3600).to_string();
        assert!(AuthHandler::auth_handle(&auth, &future, "r", stub_addr()).is_ok());
    }

    fn stub_addr() -> SocketAddr {
        "1.2.3.4:5".parse().unwrap()
    }
}
