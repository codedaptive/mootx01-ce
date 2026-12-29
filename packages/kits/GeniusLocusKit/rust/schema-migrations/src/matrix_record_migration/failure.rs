// The error the matrix-records upgrade and the legacy decoder raise.

use genius_locus_kit::matrix::MatrixRecordError;

pub(super) fn failure(reason: impl ToString) -> MatrixRecordError {
    MatrixRecordError::Corrupt(reason.to_string())
}
