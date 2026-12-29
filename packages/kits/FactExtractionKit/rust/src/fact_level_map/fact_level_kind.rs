/// One kind's resolution: the level asked for and the level applied, `None`
/// when no level at or looser than the one asked maps it. Swift:
/// `FactLevelResolution.Kind`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactLevelKind {
    pub kind: String,
    pub requested: u8,
    pub applied: Option<u8>,
}
