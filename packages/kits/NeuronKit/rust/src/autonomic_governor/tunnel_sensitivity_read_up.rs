// autonomic_governor/tunnel_sensitivity_read_up.rs
//
// The `tunnel_sensitivity_read_up` function.

use locus_kit::adjectives::AdjectiveSensitivity;

/// A tunnel's sensitivity: adjective bits 6-11 read UP to the tier at or above
/// them, as `Drawer::adjective_sensitivity_read_up` reads a drawer, so an
/// off-tier raw 20 shows as restricted. `Tunnel::adjective_sensitivity` fails
/// closed (raw 20 is secret), which would over-label the display.
pub(super) fn tunnel_sensitivity_read_up(tunnel: &locus_kit::tunnel::Tunnel) -> AdjectiveSensitivity {
    AdjectiveSensitivity::from_raw_upward((tunnel.adjective_bitmap >> 6) & 0x3f)
}
