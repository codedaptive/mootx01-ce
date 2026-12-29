//! The estate's duty debt, counted only when something that can change it
//! was written.
//!
//! A duty's count is a query over the whole estate: the chest re-bin census
//! counts the drawers of every chest, the subject census counts every drawer,
//! and the fact-extraction census folds every source. The census therefore
//! recounts a duty only when a write could have changed its count.
//!
//! The census is incremental. Per open estate it keeps the audit cursor it
//! last folded, the set of duty kinds whose count may have changed, and the
//! last count per kind. `duty_debt_at` first folds the audit events written
//! since the cursor:
//!
//!   - a verb that only flips a flag marks dirty the duties that flag feeds:
//!     `setSubject` and `subjectRefused` feed the subject backfill;
//!     `encodeComplete` and `reindexComplete` are the encode lane's own
//!     bookkeeping and feed no duty;
//!   - any other verb (a capture, a content write, a tombstone, a re-bin, an
//!     expunge, every `RowVerb`) is a structural write and marks every duty
//!     dirty.
//!
//! A duty's own batch marks that duty dirty itself (`duty_batch_ran`; the
//! scope-list duties below settle their count instead, and a span-encode
//! batch that paid a full encoder batch subtracts what it paid,
//! `duty_batch_paid`, since a full batch means debt remains): a
//! batch's writes are bitmap updates the audit log does not carry (the span
//! bit, the subject columns, the facts bits, the sweep's checkpoint rows),
//! and the drain's "remaining" after a batch must be a fresh count. A clean
//! kind answers from its last count; a dirty kind is counted again and
//! cached.
//!
//! The cursor starts at the caller's `now` on the first census of an open
//! (the last instant of the previous millisecond, so a write stamped in the
//! same millisecond as the census is not lost), and everything is dirty at
//! that point, so the first answer is a full count and an estate with a
//! long audit history is never folded from its first event. The fold is
//! bounded (`AUDIT_FOLD` events per page, `MAX_FOLDS` pages per call); a
//! burst longer than that marks everything dirty and moves the cursor to
//! the last event read, so a write is never skipped, only counted a call
//! later.
//!
//! Three duties owe a list of scopes rather than a count: the room topics
//! (rooms), the wing lexicon (wings) and the chest re-bin (wing and room
//! pairs). Their fresh count keeps that list (`owed_scopes`), and their batch
//! pays from it: a scope it builds leaves the list and the count drops by one
//! (`duty_scope_paid`); a scope whose build is refused (over budget, too few
//! sources, no vocabulary) stays owed and is set aside (`duty_scope_refused`)
//! until the duty is next counted fresh. The room-topics and wing-lexicon
//! batches settle the census themselves instead of marking it dirty:
//! recounting would load every room's or every wing's cohort after each batch
//! of one scope, and a refused scope would be retried on every pass. Their
//! writes land in CorpusKit tables only, so the scopes they did not build
//! cannot have changed; any audit write still marks the duty dirty and
//! recounts it. A chest re-bin batch that re-binned nothing leaves its count
//! clean; one that re-binned a room wrote a re-bin audit event, so its count
//! is taken fresh.
//!
//! Every answer `duty_debt_at` gives is also kept as a reading (the count and
//! the instant it was given). The drain status reads the readings of the
//! three derived-signal duties that scan the estate per wing or per room (the
//! wing lexicon, the room topics, the lattice score) instead of taking those
//! counts itself, since a status call would otherwise load every wing's and
//! room's cohort. A handle the queue has not counted yet has no reading and
//! its lanes say so.

mod audit_fold;
mod capture_verb;
mod duties_touched_by;
mod duty_calm;
#[allow(clippy::module_inception)]
mod duty_census;
mod duty_census_by_handle;
mod duty_census_reading;
mod duty_debt_status;
mod estate_coordinator_batches;
mod estate_coordinator_census_lane;
mod estate_coordinator_debt;
mod estate_coordinator_duty_debt_status;
mod estate_coordinator_lane_off_debt;
mod estate_coordinator_retain_wing_holds;
mod estate_coordinator_scopes;
mod held_span_lane_debt;
mod max_folds;
mod span_encode_lane_off_reason;
mod span_lane_debt;

pub use audit_fold::AUDIT_FOLD;
pub(crate) use capture_verb::CAPTURE_VERB;
pub use duties_touched_by::duties_touched_by;
pub use duty_calm::DutyCalm;
pub use duty_census::DutyCensus;
pub use duty_census_by_handle::DutyCensusByHandle;
pub use duty_census_reading::DutyCensusReading;
pub use duty_debt_status::DutyDebtStatus;
pub use max_folds::MAX_FOLDS;
pub(crate) use span_lane_debt::SpanLaneDebt;
