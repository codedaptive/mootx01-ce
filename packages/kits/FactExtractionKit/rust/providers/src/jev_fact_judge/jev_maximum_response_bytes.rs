//! The cap on a Jev response body.
/// The response body cap: 64 KiB. A `stated` answer is a few hundred bytes;
/// anything near the cap is not an answer.
pub const JEV_MAXIMUM_RESPONSE_BYTES: usize = 65_536;
