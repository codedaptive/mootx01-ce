// signal_read/signal_selector.rs — SignalSelector, the kind, model and scope of one signal.

use super::{SignalKind, SignalScope};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignalSelector { pub kind: SignalKind, pub model: String, pub scope: SignalScope }
