// capture_frame.rs: the capture verb's frame.

use super::{LatticeAnchor, RoomId};

/// Capture frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureFrame {
    pub content: String,
    /// Capture channel raw value (typed=0, voiced=1, ocr=2,
    /// imported_file=3, sensor=4). Kept as i64 raw value at the GLK
    /// boundary; the coordinator maps it to locus_kit::CaptureChannel
    /// at dispatch.
    pub channel: i64,
    /// Content kind raw value (prose=0, code=1, transcript=2, list=3,
    /// structured_json=4, image_caption=5).
    pub kind: i64,
    /// Sensitivity raw value (scale-gapped 0/16/32/48; normal=0, elevated=16,
    /// restricted=32, secret=48; default 0).
    pub sensitivity: i64,
    pub lineage_id: Option<String>,
    pub room: RoomId,
    pub lattice_anchor: LatticeAnchor,
    pub added_by: String,
    pub embedding_model_id: String,
    /// Wing to file the drawer into. `None` falls through to the
    /// estate default ("Agentic Memory"). Supply `Some(name)` to route a
    /// drawer into a specific wing at capture time (e.g. "User Canon",
    /// "Personal").
    pub wing: Option<String>,
}
