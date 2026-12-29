use super::DrawerMapping;
use crate::signature_key::signature_key;
use locus_kit::tunnel_operational::TunnelKind;

impl DrawerMapping {
    /// Stable signature for tunnel de-duplication. Keyed on the endpoint
    /// wing/room, the target room, the raw label, and the kind's raw value — all
    /// stable across re-imports (unlike the source drawer id, which the
    /// supersession cascade re-mints). The parts are joined by `signature_key`'s
    /// length-prefixed encoding (each part's UTF-8 byte length, a colon, then the
    /// part), so two signatures are equal only when every part is equal.
    pub fn tunnel_signature(
        source_wing: &str,
        source_room: &str,
        target_room: &str,
        label: &str,
        kind: TunnelKind,
    ) -> String {
        signature_key(&[source_wing, source_room, target_room, label, &kind.raw_value().to_string()])
    }
}

#[cfg(test)]
#[path = "tunnel_signature_tests.rs"]
mod tests;
