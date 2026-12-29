// matrix/calibration/matrix_calibration_outcome.rs — the outcome of one
// calibrated claim.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MatrixCalibrationOutcome {
    Success,
    Failure,
}
