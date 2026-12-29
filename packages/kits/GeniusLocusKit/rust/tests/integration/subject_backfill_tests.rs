//! Verification for the subject-backfill rider seam — Rust twin of
//! `SubjectBackfillCycleTests.swift`, plus the DARK-LANE gate pin: the
//! Rust lane ships with NO producer, the sweep refuses by default, and
//! the drain lane does not render. Everything pinned is DETERMINISTIC;
//! producer output text is never pinned (stubs are fixtures, not model
//! claims).

mod lanes;
mod over_length;
mod refusals;
mod support;
mod sweep;
