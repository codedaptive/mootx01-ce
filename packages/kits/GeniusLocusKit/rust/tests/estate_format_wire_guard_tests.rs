//! Estate-format admission on the Rust port: the check, the wiring guard and the
//! fresh-provision order. Twin of Swift's `requireCurrent` and of its wiring
//! and provisioning sequence (EstateLifecycle).
//!
//! Three groups:
//!
//! 1. `check_*`: `EstateFormatStore::require_current` on every stamp state the
//!    contract names. An exact refusal is compared exactly; the Storage variant is matched
//!    by variant only, with no reason equality. Each check runs against a
//!    counting storage, and the estate's files are compared byte for byte
//!    around it. The check must neither write nor move files.
//!    `stored_component_*`: one stored major or minor at a time, outside the u32
//!    range or at its maximum, through the reader and the gate.
//! 2. `wire_*`: the public wiring entry points (`wire_substores`,
//!    `wire_glk_substores`, `wire_glk_substores_readonly`) on a stamp that is
//!    invalid, missing or malformed. The refusal must come before the Corpus
//!    opens, reconciles, applies the composite schema or writes anything.
//!    Positive controls admit the current format through every entry point and
//!    verify that LocusOnly bypasses the format check.
//! 3. `provision_admission::*`: fresh provisioning on one storage or a separate
//!    backing stamps the fresh formats after successful default-encoder provisioning
//!    (skipped for LocusOnly) and before wiring. A wiring failure retains those
//!    stamps and closes the estate. A historical backing stamp is refused
//!    and not upgraded. A refused default-encoder write leaves no stamp on the
//!    source or the backing, on one physical estate or two.

mod check;
mod provision_admission;
mod stored_component;
mod support;
mod wire_guard;
