/// The caller's banner and the unmodified invalid `MOOTX01_HTTP_PORT` value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpPortRefusal {
    pub banner: String,
    pub value: String,
}
