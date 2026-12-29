//! Default wing constants and definitions.
//!
//! the estate's default wing name is the fixed constant
//! `DEFAULT_WING_NAME` ("Agentic Memory"). At provision time, GeniusLocusKit
//! seeds seven named wings, each with a hint memory in the normal room
//! `HINT_ROOM` ("AI_Charter_Hint"). These constants drive the per-capture wing
//! assignment (in `estate_verbs/capture.rs`). GeniusLocusKit's `seed_default_wings` calls
//! `estate_verbs/seed_wing.rs::seed_wing` once per wing.
//!
//! Seven seeded wings:
//! 1. Agentic Memory — the default wing for all `capture` calls
//! 2. User Canon
//! 3. Source Corpus
//! 4. Personal
//! 5. Professional
//! 6. Projects
//! 7. Temp
//!
//! Hint text is cross-port canonical text: it must match the other port verbatim,
//! and the two wing lists stay in lockstep.

mod charter_drawer_id;
mod charter_seed_unix_ms;
mod default_wing_name;
mod default_wings_table;
mod hint_added_by;
mod hint_room;
mod hint_udc_code;
mod wing_definition;

pub use self::charter_drawer_id::charter_drawer_id;
pub use self::charter_seed_unix_ms::CHARTER_SEED_UNIX_MS;
pub use self::default_wing_name::DEFAULT_WING_NAME;
pub use self::default_wings_table::DEFAULT_WINGS;
pub use self::hint_added_by::HINT_ADDED_BY;
pub use self::hint_room::HINT_ROOM;
pub use self::hint_udc_code::HINT_UDC_CODE;
pub use self::wing_definition::WingDefinition;
