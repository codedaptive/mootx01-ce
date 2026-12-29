// derivation_disposition.rs: the disposition of a received derivation.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DerivationDisposition { Ready, Accepted, Waiting, Stale, Refused, Invalid, Retained }
