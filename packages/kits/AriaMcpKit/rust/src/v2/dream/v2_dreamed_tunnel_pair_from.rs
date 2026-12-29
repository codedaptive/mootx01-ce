use super::V2DreamedTunnelPair;

impl From<neuron_kit::DreamTunnelPair> for V2DreamedTunnelPair {
    fn from(pair: neuron_kit::DreamTunnelPair) -> Self {
        Self { source_drawer_id: pair.source_drawer_id, target_drawer_id: pair.target_drawer_id }
    }
}
