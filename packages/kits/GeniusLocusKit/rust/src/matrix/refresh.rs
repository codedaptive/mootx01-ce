//! One background refresh owner per estate. The worker never takes the
//! request-serving coordinator mutex, including when publishing its result.

use std::sync::{Arc, Condvar, Mutex};

use super::{MatrixRecordError, MatrixTier};

mod matrix_refresh_disposition;
mod matrix_refresh_limits;
mod matrix_refresh_status;
mod matrix_refresh_ticket;
mod matrix_refresh_worker;
#[cfg(feature = "test-seams")]
mod refresh_test_seams;

pub use matrix_refresh_disposition::MatrixRefreshDisposition;
pub use matrix_refresh_limits::MatrixRefreshLimits;
pub use matrix_refresh_status::MatrixRefreshStatus;
pub use matrix_refresh_ticket::MatrixRefreshTicket;
pub use matrix_refresh_worker::MatrixRefreshWorker;
#[cfg(feature = "test-seams")]
pub use refresh_test_seams::RefreshTestSeams;

type RefreshResult = Result<Option<Arc<MatrixTier>>, MatrixRecordError>;
struct Run {
    result: Mutex<Option<RefreshResult>>,
    done: Condvar,
    training: bool,
}
