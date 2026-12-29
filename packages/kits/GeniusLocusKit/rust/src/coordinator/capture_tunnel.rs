//! `EstateCoordinator::capture_tunnel`: File one typed tunnel through the mounted estate addressed
//! by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - typed tunnel capture and settlement

    /// File one typed tunnel through the mounted estate addressed by `handle`.
    /// The explicit epoch-millisecond clock is the established Rust LocusKit capture
    /// convention; GLK adds only the stale/quiesced handle gate.
    pub fn capture_tunnel(
        &self,
        handle: &EstateHandle,
        frame: TunnelCaptureFrame,
        now: i64,
    ) -> Result<Tunnel, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        estate
            .capture_tunnel(frame, now)
            .map_err(|e| remap("captureTunnel", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
