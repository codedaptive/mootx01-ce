use serde::Serialize;

use super::EstateDrain;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EstateDrainData {
    pub drains: Vec<EstateDrain>,
}
