use super::RowStateCluster;

impl RowStateCluster {
    /// `true` when this is the believed/active cluster (A). Every
    /// other cluster is a retired lifecycle stage.
    pub fn is_active(self) -> bool {
        self == RowStateCluster::A
    }
}
