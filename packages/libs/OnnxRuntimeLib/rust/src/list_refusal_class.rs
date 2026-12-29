#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRefusalClass {
    NoSuchFile,
    InvalidProtobuf,
    InvalidGraph,
    Other,
}
