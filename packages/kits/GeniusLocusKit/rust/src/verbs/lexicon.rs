// lexicon.rs — the AriaLexiconLib vocabulary and the GLK verb error taxonomy.
//
// The AriaLexiconLib vocabulary is duplicated here as data, including the
// §7.2 acceptance matrix, so the conformance tests in `tests/verb_parity.rs`
// can check it. `AriaLexiconLib/rust/` is a fully implemented Rust crate; GLK
// deliberately keeps this internal vocabulary mirror rather than taking a
// crate dependency on it, so the GLK conformance gate has no external coupling
// and the parity test remains the only contract point.
//
// `VerbError` and `VERB_NAMES` live in this module rather than a separate one:
// both are pure vocabulary (the error-case taxonomy and the nine-verb name
// array) and belong alongside the other lexicon primitives (`Verb`, `Noun`,
// `SurfaceTarget`). The live dispatch lives in `coordinator/`
// (`EstateCoordinator`'s methods), which imports `VerbError` from here.

mod acceptance;
mod adjective;
mod noun;
mod noun_role;
mod surface_target;
mod verb;
mod verb_error;
mod verb_flow;
mod verb_names;

pub use acceptance::Acceptance;
pub use adjective::Adjective;
pub use noun::Noun;
pub use noun_role::NounRole;
pub use surface_target::SurfaceTarget;
pub use verb::Verb;
pub use verb_error::VerbError;
pub use verb_flow::VerbFlow;
pub use verb_names::VERB_NAMES;
