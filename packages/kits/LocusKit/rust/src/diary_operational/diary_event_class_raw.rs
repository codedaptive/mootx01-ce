use super::DiaryEventClass;

impl DiaryEventClass {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from the low 4 bits. Returns `Capture` for unrecognised
    /// raw values — surfacing an unknown future event class as the
    /// default "drawer / fact was written" is the safest baseline.
    pub fn from_raw(v: i64) -> DiaryEventClass {
        match v {
            0 => DiaryEventClass::Capture,
            1 => DiaryEventClass::Mutation,
            2 => DiaryEventClass::Withdraw,
            3 => DiaryEventClass::Expunge,
            4 => DiaryEventClass::Propose,
            5 => DiaryEventClass::Associate,
            6 => DiaryEventClass::Learn,
            7 => DiaryEventClass::SignalEmission,
            8 => DiaryEventClass::Maintenance,
            9 => DiaryEventClass::Migration,
            10 => DiaryEventClass::Training,
            11 => DiaryEventClass::AuditTombstone,
            _ => DiaryEventClass::Capture,
        }
    }
}
