use super::duty_guard::duty_guard;
use super::host_state::HostState;
use crate::server::redact_estate_secret;
use super::{EstateDutyState, EstateHost, EstateHostOwnership};

impl EstateHost {
    /// Starts the host. A second call while running is a no-op `Ok`; a call
    /// after `stop` is an error. A failed start stops the host the way a normal
    /// shutdown does: a host-owned estate is closed, a marker written so far is
    /// removed, and no thread is left running. A later `start` is an error.
    pub fn start(&mut self) -> Result<(), String> {
        match self.state {
            HostState::Running => return Ok(()),
            HostState::Stopped => {
                return Err("estate host was stopped; a stopped host cannot start again".to_owned())
            }
            HostState::NotStarted => {}
        }
        // Starting until `launch` returns Ok, which the listing reads as `starting`.
        // A failure below leaves the duty state `stopped`, because the same `stop`
        // a normal shutdown uses sets it.
        *duty_guard(&self.duty) = EstateDutyState::Starting;
        // Running before anything is written or started, so a failure below is
        // cleaned up by the same `stop` a normal shutdown uses.
        self.state = HostState::Running;
        let outcome = match self.write_marker() {
            Ok(()) => self.launch(),
            Err(message) => Err(message),
        };
        if let Err(message) = outcome {
            let _ = self.stop();
            return Err(redact_estate_secret(&message, self.config.connection_secret.as_deref()));
        }
        *duty_guard(&self.duty) = EstateDutyState::Running;
        Ok(())
    }

    /// Writes the estate marker when this host owns the estate and one is
    /// configured. The contents are the caller's; the write is a plain write.
    fn write_marker(&mut self) -> Result<(), String> {
        if self.config.ownership == EstateHostOwnership::Host {
            if let Some(marker) = &self.config.marker {
                std::fs::write(&marker.path, marker.contents.as_bytes()).map_err(|error| {
                    format!("cannot write the estate marker {}: {error}", marker.path.display())
                })?;
                self.marker_written = true;
            }
        }
        Ok(())
    }
}
