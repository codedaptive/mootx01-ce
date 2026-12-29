use serde::Serialize;

use super::EstateMapRoom;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateMapWing {
    pub name: String,
    pub rooms: Vec<EstateMapRoom>,
}
