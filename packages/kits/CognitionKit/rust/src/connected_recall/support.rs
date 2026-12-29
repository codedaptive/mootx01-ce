//! Test setup for connected_recall: the fixed clock, wing, filler count, walk-only id and capture helper.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

/// Fixed clock in epoch milliseconds; recall runs one second later, after
/// every capture instant.
pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const WING: &str = "w";
/// The anchor grab is the newest `max(limit, 20)` drawers by event time when
/// no corpus is registered. A and nineteen fillers fill it, so W, filed
/// first, falls outside it.
pub(super) const FILLERS: usize = 19;
/// W's id is the largest a lower-case UUID string can be, so every id
/// tie-break that involves W puts W second.
pub(super) const WALK_ONLY_ID: &str = "ffffffff-ffff-4fff-bfff-ffffffffffff";

pub(super) fn capture_at(coord: &EstateCoordinator, h: &EstateHandle, at: i64, room: &str, content: &str) -> Drawer {
    let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("94"), "alice", "test-v1");
    frame.wing = Some(WING.to_string());
    coord.capture(h, frame, at).unwrap()
}
