//! `ServingPayloads`: serving rows keyed by exact address.

use super::*;

pub(super) type ServingPayloads = std::collections::HashMap<VectorExactKey, (VectorPayload, String)>;
