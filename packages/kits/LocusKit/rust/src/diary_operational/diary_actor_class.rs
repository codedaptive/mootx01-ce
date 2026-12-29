/// What kind of actor produced this diary entry. Per spec § 5.6, bits
/// 7–9. Contiguous encoding, 5 cases used, raw values 5–7 reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum DiaryActorClass {
    User = 0,
    SubstrateDaemon = 1,
    McpAgent = 2,
    MigrationTool = 3,
    FederationPeer = 4,
}
