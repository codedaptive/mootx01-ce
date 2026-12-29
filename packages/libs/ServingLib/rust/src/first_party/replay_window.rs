use super::first_party_auth_protocol::FirstPartyAuthProtocol;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReplayWindow {
    highest_seen: u64,
    bitmap: u128,
}

impl ReplayWindow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn highest_seen(&self) -> u64 {
        self.highest_seen
    }

    pub fn bitmap(&self) -> u128 {
        self.bitmap
    }

    pub fn is_exhausted(&self) -> bool {
        self.highest_seen == u64::MAX
    }

    pub fn admit(&mut self, sequence: u64) -> bool {
        if sequence == 0 {
            return false;
        }
        if sequence > self.highest_seen {
            let delta = sequence - self.highest_seen;
            self.bitmap = if delta >= FirstPartyAuthProtocol::REPLAY_WINDOW_WIDTH {
                0
            } else {
                self.bitmap << delta
            };
            self.bitmap |= 1;
            self.highest_seen = sequence;
            return true;
        }
        let delta = self.highest_seen - sequence;
        if delta >= FirstPartyAuthProtocol::REPLAY_WINDOW_WIDTH {
            return false;
        }
        let mask = 1u128 << delta;
        if self.bitmap & mask != 0 {
            return false;
        }
        self.bitmap |= mask;
        true
    }
}
