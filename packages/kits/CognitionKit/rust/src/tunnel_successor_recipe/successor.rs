/// A predicted-next memory: the target drawer id and how many tunnels lead to
/// it from the anchor.
#[derive(Debug, Clone, PartialEq)]
pub struct Successor {
    pub id: String,
    pub weight: usize,
}
