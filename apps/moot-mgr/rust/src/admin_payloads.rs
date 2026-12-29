// admin_payloads.rs — wire payloads for the admin plane.
//
// ========================== ADMIN = PRIVILEGED WRITES =======================
// The admin plane PROVISIONS estates and drives their lifecycle (quiesce, drain)
// — it creates real MOOTs through the GLK substrate. These are the most
// privileged operations the resident host performs. moot-mgr does not remove
// estates (R-13 (MOOT_MGR_SPEC §16, Estate removal)); see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md).
// EVERY admin verb is reached ONLY through the gated control surface
// (`HttpReadApi::apply_control`), which both the local gated IPC control channel
// (UDS on Unix, named pipe on Windows) and the token+Origin HTTP control path
// dispatch through.
// The unauthenticated read surface carries no verb. Its one admin-derived route,
// `GET /api/estates`, returns a read-only snapshot. That route unions local and
// daemon `EstateAdminPayload` rows in `EstatesPayload.admin`, taking the whole
// daemon entry on an ASCII-case-insensitive UUID match; it returns no admin verbs.
//
// The payloads here are metadata only: estate identity, kind, backend, mount
// state, a verb result's ok flag and detail line, and, on a provision request,
// the zoom-window bounds, framework profile, sync mode and owner. No rung/memory
// content crosses an admin response. The serde
// renames pin the camelCase wire keys; the field names are part of the client
// contract.

// One file per payload type, its impl beside it, and the section merge.
mod estate_admin_entry;
mod estate_admin_payload;
mod estate_admin_request;
mod estate_admin_result;
mod estate_admin_result_of;
mod estate_backend_kind;
mod estate_backend_kind_raw;
mod estate_lifecycle_request;
mod merge_admin_sections;

pub use estate_admin_entry::EstateAdminEntry;
pub use estate_admin_payload::EstateAdminPayload;
pub use estate_admin_request::EstateAdminRequest;
pub use estate_admin_result::EstateAdminResult;
pub use estate_backend_kind::EstateBackendKind;
pub use estate_lifecycle_request::EstateLifecycleRequest;
pub use merge_admin_sections::merge_admin_sections;
