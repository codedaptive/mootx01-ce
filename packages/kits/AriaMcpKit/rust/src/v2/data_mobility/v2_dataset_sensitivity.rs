//! `V2DatasetSensitivity`: a filed dataset's sensitivity.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2DatasetSensitivity { Normal, Elevated, Restricted, Secret }
