//! Native keyed matrix persistence. No complete matrix is serialized or bound.

mod batch_size;
mod calibration_rows;
mod cell_rows;
mod default_cell_limit;
mod helpers;
mod matrix_record_error;
mod matrix_record_error_display;
mod matrix_record_store;
mod serializable_transaction;
mod string;

pub use batch_size::BATCH_SIZE;
pub use default_cell_limit::DEFAULT_CELL_LIMIT;
pub(crate) use helpers::{check_cancel, corrupt};
pub use matrix_record_error::MatrixRecordError;
pub use matrix_record_store::MatrixRecordStore;
pub use string::string;
