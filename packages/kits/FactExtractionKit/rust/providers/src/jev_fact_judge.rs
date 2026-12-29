//! The optional cloud fact judge:
//! TypeSafe's `jev-latest` asked one noul per candidate fact. When the estate
//! turns it on it decides in place of the on-device judge, because it separates
//! true facts from false ones far better; FACTEXTRACTIONKIT_SPEC.md records the
//! evaluation behind that.
//!
//! Off by default. It runs only when the estate's preferences hold a key and
//! the switch is on (`fact_judge_jev.key`, `fact_judge_jev.switch`); the host
//! wraps the local judge in it, and the judge reads the key in force before
//! each request (`JevKeySource`), so turning the switch off or clearing the key
//! stops requests in a running server. For each candidate, in this order:
//!
//! 1. The sensitivity gate runs before anything is built: a source whose access
//!    posture forbids leaving the device (`FactSourceAccess`: not exportable, or
//!    outside the normal tier in its adjective or its capture-time sensitivity,
//!    or vault-class) goes to the local judge, and so does a template with
//!    no meaning here, a candidate met while Jev is paused (below), one met with
//!    no key in force, and one met with a key the service refused.
//! 2. The request is built exactly as the lab's `run_jev_judge.py` built it
//!    (`jev_body`): state = span text, the fact, the template meaning; the
//!    `stated` noul with the lab's instructions and criteria; model `jev-latest`.
//! 3. One request goes through the transport (`JevTransport`; the product's is
//!    `NativeTlsJevTransport`, a hand-built HTTP/1.0 client over the
//!    `native-tls` crate already in the tree; tests use a stub). Any
//!    failure sends that candidate to the local judge, never dropping or
//!    blocking it; with no local judge it stays unjudged. A failure that names
//!    the service or the path to it (offline, timeout, rate limited, transport)
//!    pauses Jev for `JEV_PAUSE_MILLIS`, so a dead endpoint costs one timeout a
//!    minute, not one per fact; the end of a batch (`release_model`) ends the
//!    pause. A 401 or 403 refuses the key: nothing more is sent with it until
//!    the estate holds another.
//! 4. Jev's p(true) is the verdict, against the candidate's group cut
//!    (`jev_cut`): kept at or above it, dropped below (`FactJudgment::Jev`).
//!
//! The key is held in `JevKey`, whose `Debug` is redacted. It reaches only the
//! transport's `Authorization` header; no failure, log line or `Display`
//! carries it.
//!
//! Swift twin: Sources/FactExtractionKitProviders/JevFactJudge.swift.

mod fact_judge_for_jev_fact_judge;
mod io_failure;
mod jev_actions;
mod jev_body;
mod jev_claim;
mod jev_clock;
mod jev_criterion_false;
mod jev_criterion_true;
mod jev_cut;
mod jev_deadline_stream;
mod jev_fact_judge_impl;
mod jev_failure_log;
mod jev_fixed_key;
mod jev_group;
mod jev_host;
mod jev_http_response;
mod jev_instructions;
mod jev_judge_failure;
mod jev_judge_group;
mod jev_judge_setup;
mod jev_key;
mod jev_key_source;
mod jev_maximum_header_bytes;
mod jev_maximum_response_bytes;
mod jev_model;
mod jev_p_true;
mod jev_path;
mod jev_pause_millis;
mod jev_question;
mod jev_request_bytes;
mod jev_states;
mod jev_template_meaning;
mod jev_template_meanings;
mod jev_timeout;
mod jev_total_timeout;
mod jev_transport;
mod jev_transport_for_native_tls_jev_transport;
mod jev_wall_clock;
mod native_tls_jev_transport;
mod read_http_response;
mod step_timeout;

pub use jev_actions::JEV_ACTIONS;
pub use jev_body::jev_body;
pub use jev_claim::jev_claim;
pub use jev_clock::JevClock;
pub use jev_criterion_false::JEV_CRITERION_FALSE;
pub use jev_criterion_true::JEV_CRITERION_TRUE;
pub use jev_cut::jev_cut;
pub use jev_deadline_stream::JevDeadlineStream;
pub use jev_fact_judge_impl::JevFactJudge;
pub use jev_failure_log::JevFailureLog;
pub use jev_fixed_key::jev_fixed_key;
pub use jev_group::jev_group;
pub use jev_host::JEV_HOST;
pub use jev_http_response::JevHttpResponse;
pub use jev_instructions::JEV_INSTRUCTIONS;
pub use jev_judge_failure::JevJudgeFailure;
pub use jev_judge_group::JevJudgeGroup;
pub use jev_judge_setup::JevJudgeSetup;
pub use jev_key::JevKey;
pub use jev_key_source::JevKeySource;
pub use jev_maximum_header_bytes::JEV_MAXIMUM_HEADER_BYTES;
pub use jev_maximum_response_bytes::JEV_MAXIMUM_RESPONSE_BYTES;
pub use jev_model::JEV_MODEL;
pub use jev_p_true::jev_p_true;
pub use jev_path::JEV_PATH;
pub use jev_pause_millis::JEV_PAUSE_MILLIS;
pub use jev_question::JEV_QUESTION;
pub use jev_request_bytes::jev_request_bytes;
pub use jev_states::JEV_STATES;
pub use jev_template_meaning::jev_template_meaning;
pub use jev_template_meanings::JEV_TEMPLATE_MEANINGS;
pub use jev_timeout::JEV_TIMEOUT;
pub use jev_total_timeout::JEV_TOTAL_TIMEOUT;
pub use jev_transport::JevTransport;
pub use jev_wall_clock::jev_wall_clock;
pub use native_tls_jev_transport::NativeTlsJevTransport;
pub use read_http_response::read_http_response;
