/// Where an LLMLingua package loaded on the compute ladder: the unit it asked
/// for, the unit its session runs on (`neural-engine`, `gpu` or `cpu`, the
/// encoders' spelling) and why it is lower, each refused rung as
/// `<unit>: <first line of its error>` joined by `; `.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LLMLinguaPlacement {
    pub requested_unit: &'static str,
    pub unit: &'static str,
    pub fallback_reason: Option<String>,
}
