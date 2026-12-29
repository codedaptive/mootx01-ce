use serde::Serialize;

use super::EstateMapWing;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateMapData {
    pub estate_id: String,
    pub wings: Vec<EstateMapWing>,
}
