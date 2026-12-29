use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Platform {
    pub(crate) arch: String,
    pub(crate) os: String,
}
