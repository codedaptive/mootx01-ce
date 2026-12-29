use super::topology_read::TopologyRead;

impl Default for TopologyRead {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            folds: Vec::new(),
            bridges: Vec::new(),
            communities: None,
            topology_version: 2,
            coordinate_frame_version: 0,
            structure_pending: true,
            generated_ts: None,
            pending: vec![
                "topology snapshot not yet available — the autonomic governor has not completed its first duty cycle"
                    .to_string(),
            ],
        }
    }
}
