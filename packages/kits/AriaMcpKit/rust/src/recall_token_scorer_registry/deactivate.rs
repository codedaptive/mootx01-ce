//! `deactivate`: clear an estate's token scorer slot.
use genius_locus_kit::EstateHandle;

use super::locked;

pub fn deactivate(handle:&EstateHandle) {locked().remove(handle);}
