use super::ModelPackageReceiptError;

pub(super) enum ReadFailure {
    Absent,
    Refused(ModelPackageReceiptError),
}
