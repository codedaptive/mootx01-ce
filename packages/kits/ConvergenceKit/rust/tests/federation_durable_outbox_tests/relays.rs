use std::sync::Mutex;
use ed25519_dalek::PUBLIC_KEY_LENGTH;
use convergence_kit::{PeerIdentity, Relay, SignedEnvelope};

// ---- ThrowingRelay -----------------------------------------------------------

/// A Relay whose send_to always returns Err — models a hosted transport failure.
///
/// register() returns a disconnected receiver (the channel's sender is dropped
/// immediately). This is correct for test isolation: the engine holds the
/// receiver for pull(), but no envelopes will ever arrive since send_to always
/// fails and the sender side is gone.
pub(super) struct ThrowingRelay;

impl Relay for ThrowingRelay {
    fn register(&self, _identity: PeerIdentity) -> std::sync::mpsc::Receiver<SignedEnvelope> {
        // pull() always sees an empty inbox. DUR-2 only checks that push()
        // retains entries when send_to fails.
        let (_tx, rx) = std::sync::mpsc::channel();
        rx
    }

    fn broadcast(&self, _from: &PeerIdentity, _envelope: SignedEnvelope) {
        // No-op: broadcast is unused in the federation engine (send_to is used).
    }

    fn send_to(
        &self,
        _from: &PeerIdentity,
        _to_public_key: &[u8; PUBLIC_KEY_LENGTH],
        _envelope: SignedEnvelope,
    ) -> Result<(), String> {
        Err("simulated transport failure".to_string())
    }
}

/// Records every attempt and refuses only the configured recipients.
#[derive(Default)]
pub(super) struct SendRecordingRelay {
    pub(super) failing: Mutex<Vec<[u8; PUBLIC_KEY_LENGTH]>>,
    pub(super) attempts: Mutex<Vec<([u8; PUBLIC_KEY_LENGTH], Vec<u8>)>>,
}

impl Relay for SendRecordingRelay {
    fn register(&self, _identity: PeerIdentity) -> std::sync::mpsc::Receiver<SignedEnvelope> {
        let (_tx, rx) = std::sync::mpsc::channel();
        rx
    }

    fn broadcast(&self, _from: &PeerIdentity, _envelope: SignedEnvelope) {}

    fn send_to(&self, _from: &PeerIdentity, to: &[u8; PUBLIC_KEY_LENGTH], envelope: SignedEnvelope) -> Result<(), String> {
        self.attempts.lock().unwrap().push((*to, envelope.payload));
        if self.failing.lock().unwrap().contains(to) {
            Err("recipient transport failure".to_string())
        } else {
            Ok(())
        }
    }
}
