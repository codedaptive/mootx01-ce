//! Dataset handle as first-class drawer.
//!
//! The handle is an ordinary drawer with `content_kind() == ContentKind::Dataset`.
//! Its content field stores `DatasetHandleContent` JSON.
//!
//! The creation seam (`capture_dataset_handle`) is the ONLY authorised path —
//! the FDC classifier (`run_n_fdc`) is barred from emitting `ContentKind::Dataset`
//! and skips dataset-kind drawers during reclassification.
//!
//! ## Sensitivity floor invariant
//!
//! Rows appended to the backing dataset table are expected to carry sensitivity
//! at or below the handle drawer's sensitivity tier. This is an operator
//! convention: no per-row enforcement exists.
//!
//! ## JSON key convention
//!
//! `DatasetHandleContent` and `DatasetColumnSummary` use
//! `#[serde(rename_all = "camelCase")]` to match the Swift Codable defaults
//! so both legs produce byte-identical JSON keys. All six fields are in the
//! schema. The reserved signature fields (`tableSignature`, `columnSignatures`)
//! are `None` until `patch_dataset_handle_signatures_at` sets them.

mod dataset_column_summary;
mod dataset_handle_content;
mod dataset_handle_content_codec;
mod dataset_handle_embedding_model_id;
mod estate_patch_dataset_handle_content;
mod estate_patch_dataset_handle_signatures_at;
mod import_embedding_model_id;
#[cfg(test)]
mod tests;

pub use self::dataset_column_summary::DatasetColumnSummary;
pub use self::dataset_handle_content::DatasetHandleContent;
pub use self::dataset_handle_embedding_model_id::DATASET_HANDLE_EMBEDDING_MODEL_ID;
pub use self::import_embedding_model_id::IMPORT_EMBEDDING_MODEL_ID;
