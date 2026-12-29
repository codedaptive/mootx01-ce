/// The declared state raws, hard-coded so the test does not follow the enum
/// it checks: Active 0, Pending 1, Contested 2, Accepted 3, Superseded 16,
/// Decayed 17, Withdrawn 18, Expired 19, Rejected 32, Tombstoned 33. Every
/// other raw in 0..64 is undeclared (4-15, 20-31, 34-63).
pub(super) const DECLARED: [i64; 10] = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33];
