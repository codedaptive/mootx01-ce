//! `ManagerLaneGate::start_exchange`: the first step of the SCRAM-SHA-256
//! exchange. Nothing here logs a nonce or a key.

use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::open_exchange::OpenExchange;
use super::server_first::ServerFirst;
use crate::community::decode_base64::decode_base64;
use crate::community::encode_base64::{encode_base64, encode_base64url};
use std::time::Duration;

impl ManagerLaneGate {
    /// Starts an exchange from `client_first`, exactly `n,,n=,r=<client nonce>`.
    ///
    /// Checks in order: a lockout refuses `Throttled`; a `client_first` out of
    /// form refuses `ExchangeMalformed`; no stored verifier refuses
    /// `PasswordNotSet`, and a store error `Unavailable`; a set that completed
    /// while the verifier was loading refuses `ExchangeInvalid`, so no
    /// exchange holds a replaced verifier; a short random draw refuses
    /// `Unavailable`. None is counted. The load runs with the lock released.
    /// The exchange is remembered for `EXCHANGE_LIFETIME_SECONDS`, and at
    /// `MAXIMUM_OPEN_EXCHANGES` the oldest is dropped.
    pub fn start_exchange(&self, client_first: &str) -> Result<ServerFirst, ManagerLaneRefusal> {
        let load_generation = {
            let state = self.lock();
            Self::refuse_if_throttled(&state.throttle, (self.clock)())?;
            state.generation
        };
        let client_nonce = client_first
            .strip_prefix("n,,n=,r=")
            .filter(|nonce| is_client_nonce(nonce))
            .ok_or(ManagerLaneRefusal::ExchangeMalformed)?;
        let verifier = self
            .store
            .load()
            .map_err(|_| ManagerLaneRefusal::Unavailable)?
            .ok_or(ManagerLaneRefusal::PasswordNotSet)?;
        let mut state = self.lock();
        if state.generation != load_generation {
            return Err(ManagerLaneRefusal::ExchangeInvalid);
        }
        let nonce = format!("{client_nonce}{}", encode_base64(&self.draw(Self::SERVER_NONCE_BYTES)?));
        let id = encode_base64url(&self.draw(Self::EXCHANGE_ID_BYTES)?);
        let server_first = format!("r={nonce},s={},i={}", encode_base64(&verifier.salt), self.iterations);
        let now = (self.clock)();
        state.exchanges.retain(|open| open.expires_at > now);
        if state.exchanges.len() >= Self::MAXIMUM_OPEN_EXCHANGES {
            state.exchanges.remove(0);
        }
        state.exchanges.push(OpenExchange {
            id: id.clone(),
            client_first_bare: format!("n=,r={client_nonce}"),
            server_first: server_first.clone(),
            nonce,
            verifier,
            expires_at: now + Duration::from_secs(Self::EXCHANGE_LIFETIME_SECONDS),
        });
        Ok(ServerFirst { exchange: id, server_first })
    }
}

/// A nonce with no `,` that is strict base64 of at least
/// `CLIENT_NONCE_MINIMUM_BYTES` bytes.
fn is_client_nonce(nonce: &str) -> bool {
    !nonce.contains(',')
        && decode_base64(nonce).is_some_and(|bytes| bytes.len() >= ManagerLaneGate::CLIENT_NONCE_MINIMUM_BYTES)
}

#[cfg(test)] #[path = "start_exchange_tests.rs"] mod tests;
