use super::DiaryBatchMembership;

impl DiaryBatchMembership {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn from_raw(v: i64) -> DiaryBatchMembership {
        match v {
            0 => DiaryBatchMembership::Standalone,
            1 => DiaryBatchMembership::BatchStart,
            2 => DiaryBatchMembership::BatchMember,
            3 => DiaryBatchMembership::BatchEnd,
            _ => DiaryBatchMembership::Standalone,
        }
    }
}
