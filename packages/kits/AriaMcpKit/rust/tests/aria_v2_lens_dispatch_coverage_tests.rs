//! Dispatch-level coverage for 7 ARIA v2 lens operations through the production
//! server path — `Dispatcher::new` + `Dispatcher::handle` with a properly-formed
//! `tools/call` JSON-RPC 2.0 request.
//!
//! Operations covered:
//!   moot_lens_anticipate, moot_lens_bias, moot_lens_constellation,
//!   moot_lens_drift, moot_lens_latent_themes, moot_lens_overlap (refusal),
//!   moot_lens_rhythm.
//!
//! # V2 success envelope shape
//!
//! `crate::v2::render::success` produces:
//! ```json
//! {
//!   "isError": false,
//!   "content": [{ "type": "text", "text": "..." }],
//!   "structuredContent": {
//!     "surface_version": "v2",
//!     "tool": "<operation name>",
//!     "data": { /* operation-specific camelCase keys */ },
//!     "meta": { ... }
//!   }
//! }
//! ```
//!
//! The two discriminating assertions per happy-path test:
//! 1. `structuredContent.tool == <operation>` — wrong if the wrong handler ran.
//! 2. At least one named key in `structuredContent.data` is non-null — wrong if
//!    the handler was replaced by a stub returning an empty success.
//!
//! # moot_lens_overlap — contracted refusal of an unregistered comparison estate
//!
//! `CoordinatorRecallLensLower::comparison_handle` looks up the supplied
//! `comparison_estate_id` UUID among the registered peers (the registry's
//! extras). The single-estate `make_dispatcher()` registers no peer, so any
//! unregistered UUID causes `comparison_handle` to return `Err(())`.
//! `execute_recall` maps `Err(())` from the lower to a `lens_unavailable` refusal
//! wrapped in `isError: true`. That refusal is the contracted behaviour
//! (Interface § 8.1, `moot_lens_overlap` Errors), and this test pins it.
//!
//! # Model test
//!
//! The harness shape (make_dispatcher / tools_call / dispatch_and_unwrap) matches
//! `aria_v2_federated_recall_dispatch_coverage_tests.rs`.
//!
//! The tests live in `aria_v2_lens_dispatch_coverage_tests/`: the happy paths in
//! `happy_paths.rs`, the overlap refusal in `overlap_refusal.rs`, and the harness
//! in `support.rs`.

mod support;
mod happy_paths;
mod overlap_refusal;
