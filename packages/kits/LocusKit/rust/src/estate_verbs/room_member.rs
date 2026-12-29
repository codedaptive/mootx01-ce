#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomMember {
    pub drawer_id: String,
    pub chest_id: String,
    pub state: i64,
    pub tier: i64,
}
