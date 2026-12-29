use super::TunnelCaptureFrame;
use crate::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};

impl TunnelCaptureFrame {
    /// Construct a `TunnelCaptureFrame` with `kind` defaulting to
    /// `TunnelKind::References`, `origin_class` defaulting to
    /// `TunnelOriginClass::UserExplicit`, and both drawer ids `None`
    /// (a room-level edge).
    pub fn new(
        source_wing: impl Into<String>,
        source_room: impl Into<String>,
        target_wing: impl Into<String>,
        target_room: impl Into<String>,
        label: impl Into<String>,
        added_by: impl Into<String>,
    ) -> Self {
        Self {
            source_wing: source_wing.into(),
            source_room: source_room.into(),
            source_drawer_id: None,
            target_wing: target_wing.into(),
            target_room: target_room.into(),
            target_drawer_id: None,
            label: label.into(),
            kind: TunnelKind::References,
            added_by: added_by.into(),
            origin_class: TunnelOriginClass::UserExplicit,
            lifecycle: TunnelLifecycle::Active,
        }
    }
}
