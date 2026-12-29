//! `MOOTAI_CHILD`, in its own file because `set_mootai_child` sets it and
//! `mootai_child` reads it, and a static has one definition.

use std::sync::OnceLock;
use model_runtime_kit::mootai_child::MootAIChild;

/// The mootai child this process routes its models through. The lattice and
/// recall-compression builders call `runtime::configure_mootai_child_from_settings`,
/// and `runtime::configured_extraction_cycle` calls the runtime's `try_configure_mootai_child`,
/// before handing the process manager to a model consumer. The first successful install wins.
pub(super) static MOOTAI_CHILD:OnceLock<MootAIChild>=OnceLock::new();
