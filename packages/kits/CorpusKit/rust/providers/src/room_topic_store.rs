//! Independent room NMF basis and kind-3 chest vectors over the existing
//! generation registry. No per-drawer NMF family is created.
use corpus_kit::basis_store::BasisStore;
use persistence_kit::Storage;
use std::sync::Arc;
use synapsekit::VectorStore;

mod build;
mod currency;
mod membership_needs_rebuild;
mod query;
mod room_topic_build_options;
mod room_topic_build_report;
mod room_topic_chest;
mod room_topic_document;
mod room_topic_label;
mod room_topic_membership_row;
mod room_topic_read;
mod store_core;
mod topic_basis;
mod topic_basis_needs_rebuild;
mod topic_live_documents;
mod topic_live_member;

pub use room_topic_build_options::RoomTopicBuildOptions;
pub use room_topic_build_report::RoomTopicBuildReport;
pub use room_topic_chest::RoomTopicChest;
pub use room_topic_document::RoomTopicDocument;
pub use room_topic_label::RoomTopicLabel;
pub use room_topic_membership_row::RoomTopicMembershipRow;
pub use room_topic_read::RoomTopicRead;

pub struct RoomTopicStore { storage: Arc<dyn Storage>, vectors: Arc<VectorStore>, basis: BasisStore }
