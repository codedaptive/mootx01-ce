use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::TunnelCaptureFrame;
use crate::telemetry::epoch_ms_to_secs;
use crate::tunnel::Tunnel;
use intellectus_lib::{report, EventKind, StatSample};
use uuid::Uuid;
use substrate_kernel::bit_field;

impl Estate {
    // -----------------------------------------------------------------------
    // capture (tunnel)
    // -----------------------------------------------------------------------

    /// File a new standalone **tunnel** (graph edge) into the estate.
    ///
    /// `capture` is legal on exactly two nouns — drawer and tunnel. Rust has
    /// no overloading, so the tunnel entry point is `capture_tunnel`.
    ///
    /// Byte-identical to the row the supersession cascade writes
    /// (`add_drawer_with_cascade`): builds a `Tunnel` with the same all-zero
    /// bitmap defaults and files it through `DrawerStore::add_tunnel`, which
    /// stamps it through `stamped_tunnel` and inserts the row — exactly what
    /// the cascade does for its `supersedes` tunnel. One tunnel shape, two
    /// entry points.
    ///
    /// # Genesis-event treatment
    ///
    /// Drawer capture emits a gated genesis `AuditEvent` (`gated_capture` →
    /// `audit_gate::admit`). The supersession cascade does **not** emit such
    /// an event for the tunnel it files — it stamps and inserts the tunnel
    /// row, and `add_tunnel` does the same. To stay byte-identical to what the
    /// cascade produces, standalone tunnel capture files through
    /// `add_tunnel`, with no genesis event.
    ///
    /// `now` (epoch milliseconds) is threaded in per the deterministic-clock rule.
    /// The Capture event reports that same instant in epoch seconds.
    ///
    /// # Errors
    ///
    /// Returns `LocusKitError::InvalidContent` when either endpoint's
    /// `wing`/`room`, or `label`, or `added_by` is empty.
    pub fn capture_tunnel(
        &self,
        frame: TunnelCaptureFrame,
        now: i64,
    ) -> Result<Tunnel, LocusKitError> {
        if frame.source_wing.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "sourceWing must not be empty".to_string(),
            ));
        }
        if frame.source_room.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "sourceRoom must not be empty".to_string(),
            ));
        }
        if frame.target_wing.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "targetWing must not be empty".to_string(),
            ));
        }
        if frame.target_room.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "targetRoom must not be empty".to_string(),
            ));
        }
        if frame.label.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "label must not be empty".to_string(),
            ));
        }
        if frame.added_by.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "addedBy must not be empty".to_string(),
            ));
        }

        // Encode origin_class into bits 6–8 and lifecycle into bits 3–5 of
        // the tunnel operational bitmap. The decoders (`Tunnel::origin_class()`
        // / `Tunnel::lifecycle()` in `tunnel_operational.rs`) use
        // `bit_field::extract_field` with the same shift/width, so these
        // writes are the exact inverse. Defaults (`UserExplicit`, `Active` —
        // both raw 0) produce 0, so a default tunnel keeps an all-zero bitmap
        // in these bits (spec § 5.6 / cookbook §2.4).
        let op_bitmap = bit_field::write_field(
            frame.lifecycle.raw_value(),
            bit_field::write_field(frame.origin_class.raw_value(), 0, 6, 3),
            3,
            3,
        );
        let mut tunnel = Tunnel::new(
            Uuid::new_v4().to_string(),
            frame.source_wing,
            frame.source_room,
            frame.target_wing,
            frame.target_room,
            frame.label,
            frame.added_by,
            now,
        );
        tunnel.kind = frame.kind;
        tunnel.source_drawer_id = frame.source_drawer_id.clone();
        tunnel.target_drawer_id = frame.target_drawer_id.clone();
        tunnel.operational_bitmap = op_bitmap;
        // The store stamps the endpoint drawers' highest tier into the stored
        // row (the sensitivity ceiling, `DrawerStore::add_tunnel`); the
        // returned tunnel carries it too. A tunnel the store filed and cannot
        // read back is an error, never a return of the unstamped bitmap.
        self.store.add_tunnel(&tunnel)?;
        tunnel.adjective_bitmap = self.store.get_tunnel(&tunnel.id)?
            .ok_or_else(|| LocusKitError::TunnelNotFound { id: tunnel.id.clone() })?
            .adjective_bitmap;
        // Emit a Capture event for the new tunnel. NounType::Tunnel = 1 is
        // wire-stable, matching the Swift NounType raw value.
        report!(StatSample::event(
            EventKind::Capture,
            1i64,
            tunnel.id.clone(),
            self.estate_uuid().to_string(),
            epoch_ms_to_secs(now),
        ));
        Ok(tunnel)
    }
}
