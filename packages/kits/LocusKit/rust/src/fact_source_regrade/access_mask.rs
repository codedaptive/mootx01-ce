/// The access fields: adjective bits 6-23 (sensitivity 6-11, exportability
/// 12-17, trust 18-23). A change in any of them is a re-grade, and a re-grade
/// copies all of them from the source.
pub const ACCESS_MASK: i64 = (1 << 24) - (1 << 6);
