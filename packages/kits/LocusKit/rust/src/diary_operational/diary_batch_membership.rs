/// Whether this entry is standalone or part of a batch operation. Per
/// spec § 5.6, bits 10–12. Contiguous encoding, 4 cases used, raws 4–7
/// reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum DiaryBatchMembership {
    Standalone = 0,
    BatchStart = 1,
    BatchMember = 2,
    BatchEnd = 3,
}
