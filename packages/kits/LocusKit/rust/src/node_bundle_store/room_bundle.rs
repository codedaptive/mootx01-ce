use substrate_types::count_vector::CountVector256;

/// One (room, bundle) entry returned by [`NodeBundleStore::rooms`](super::NodeBundleStore::rooms).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomBundle {
    pub room: String,
    pub bundle: CountVector256,
}
