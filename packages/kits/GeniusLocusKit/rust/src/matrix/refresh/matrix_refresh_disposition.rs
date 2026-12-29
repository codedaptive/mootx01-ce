// matrix/refresh/matrix_refresh_disposition.rs — whether a request started a
// pass or joined the active one.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixRefreshDisposition {
    Queued,
    Coalesced,
}
