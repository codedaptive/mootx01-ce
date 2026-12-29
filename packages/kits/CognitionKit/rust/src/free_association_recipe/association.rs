/// One associated memory: the drawer the walk reached and its activation (the
/// fraction of walk steps that landed there). Strongest association first.
#[derive(Debug, Clone, PartialEq)]
pub struct Association {
    pub drawer_id: String,
    pub activation: f64,
}
