/// Current envelope format version. Bumped only when the payload shape
/// changes; [`decode`](crate::palace_payload_envelope::decode()) refuses any other version.
pub const FORMAT_VERSION: i64 = 1;
