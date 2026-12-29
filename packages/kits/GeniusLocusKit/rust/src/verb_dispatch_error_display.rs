// verb_dispatch_error_display.rs: the text of `VerbDispatchError`. Swift has no such
// union: each variant renders as the Swift `GeniusLocusKitError`, `VerbError` or
// `EstateFormatError` case it stands for.

use std::fmt;

use crate::coordinator::{GeniusLocusKitError, VerbDispatchError};

impl fmt::Display for VerbDispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Delegated so the estate texts live once, in `GeniusLocusKitError`'s Display.
            Self::EstateNotOpen { estate_uuid } => {
                fmt::Display::fmt(&GeniusLocusKitError::EstateNotOpen { estate_uuid: *estate_uuid }, f)
            }
            Self::EstateQuiesced { estate_uuid } => {
                fmt::Display::fmt(&GeniusLocusKitError::EstateQuiesced { estate_uuid: *estate_uuid }, f)
            }
            Self::RecallLaneUnavailable { lane } => {
                write!(f, "recall lane '{}' is not available in this version", lane.raw_value())
            }
            Self::Verb(inner) => fmt::Display::fmt(inner, f),
            Self::SourceDrawerNotFound { drawer_id } => {
                write!(f, "sourceDrawerID '{drawer_id}' names no drawer in this estate")
            }
            Self::FactNotProvisional { fact_id } => write!(f, "fact {fact_id} is not provisional"),
            Self::EstateFormat(inner) => fmt::Display::fmt(inner, f),
        }
    }
}
