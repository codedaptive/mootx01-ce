/// Request text bound, in UTF-8 bytes: a candidate's fields and its span. The
/// span budget counts content tokens (up to 2046), not bytes, so a span of long
/// tokens can exceed this bound, and the runtime then refuses the request.
pub const INPUT_LIMIT: usize = 64 * 1024;
