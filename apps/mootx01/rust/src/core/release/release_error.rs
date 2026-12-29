//! Why a release step failed.

mod display;
mod from_io_error;

#[derive(Debug)]
pub enum ReleaseError {
    Network(String),
    Checksum(String),
    Io(std::io::Error),
}
