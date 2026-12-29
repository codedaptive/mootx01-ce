// spreading_activation/activation.rs
//
// The `Activation` struct.

/// One node's activation: the fraction of walk steps that landed on it, in
/// `[0, 1]`. Higher = more strongly associated with the seed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Activation {
    pub node: usize,
    pub activation: f64,
}
