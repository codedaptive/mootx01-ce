//! The Jev judge (`jev_fact_judge.rs`), through a stub transport and canned
//! response bytes only: no test makes a network call, and the key is a canned
//! fixture string.
//!
//!   request     — the body is the lab's request, byte for byte (the shared
//!                 fixture string the Swift twin checks too), the claim form,
//!                 and the HTTP/1.0 request bytes.
//!   gate        — a private, secret, restricted, non-exportable, vault-class
//!                 or unknown-sensitivity source sends nothing and gets the
//!                 local verdict; a permitted one sends one request.
//!   fallback    — offline, timeout, rate limit, redirect, any other status,
//!                 an oversized, malformed or out-of-range answer, and any
//!                 other transport failure each give the local verdict, or
//!                 unjudged with no local judge.
//!   response    — the reader takes a whole HTTP/1.x answer and refuses a
//!                 chunked body, a disagreeing length, a body past the cap and
//!                 a non-HTTP status line.
//!   cuts        — the group table.
//!   key         — no failure, log line or `Debug` carries the key.
//!
//! The extractor case (below the cut dropped, at or above stored as Jev's, the
//! floor keeping it) is in fact_judge_stage_conformance_tests.rs, beside the
//! conformance extractor it uses. Swift twin:
//! Tests/FactExtractionKitTests/JevFactJudgeTests.swift.

mod cuts;
mod fallback;
mod request_and_gate;
mod response;
mod support;
