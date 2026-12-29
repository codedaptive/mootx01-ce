use super::DiaryActorClass;

impl DiaryActorClass {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 3-bit slice. Returns `User` for unrecognised
    /// raw values — the neutral baseline.
    pub fn from_raw(v: i64) -> DiaryActorClass {
        match v {
            0 => DiaryActorClass::User,
            1 => DiaryActorClass::SubstrateDaemon,
            2 => DiaryActorClass::McpAgent,
            3 => DiaryActorClass::MigrationTool,
            4 => DiaryActorClass::FederationPeer,
            _ => DiaryActorClass::User,
        }
    }
}
