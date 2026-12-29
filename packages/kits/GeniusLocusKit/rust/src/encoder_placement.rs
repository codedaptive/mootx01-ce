//! Where each of an estate's encoders runs, as one read: the span encoder
//! (the Arctic recall and duty encoder) and the cross encoder (the MiniLM
//! pair classifier behind the retrieval-time rerank stage), each for both
//! lanes (`EncoderLane`: recall, bulk). The serve runtime prints one stderr
//! line per report after encoder activation and the estate status carries
//! the list.
//!
//! Each report names the unit its lane requested (`encoder.compute_unit` for
//! the recall lane, `encoder.bulk_compute_unit` for the bulk lane, both
//! `neural-engine` by default; `encoder_compute_units.rs`) and the unit it
//! runs on. While the two units match, the bulk lane shares the recall lane's
//! encoder and reports its placement; otherwise the bulk lane reports its own
//! encoder, or `not-loaded` while none is held (built on first bulk use,
//! released when the span-encode queue is empty).

mod encoder_placement_kind;
mod encoder_placement_report;
mod encoder_placement_unit;
mod encoder_placements;

pub use encoder_placement_kind::EncoderPlacementKind;
pub use encoder_placement_report::EncoderPlacementReport;
pub use encoder_placement_unit::EncoderPlacementUnit;
