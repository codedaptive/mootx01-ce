//! P05 Q01/Q04 stored-span retrieval and centroid coverage; Swift twin is
//! `P05ArcticCentroidTests.swift` and both use the shared JSON fixture.
//! The pieces live in p05_arctic_centroid_tests/; the fixture, encoder and
//! checkpoint readers they share are in `support.rs`.

mod commit_counts;
mod keyed_fold;
mod lanes;
mod lifecycle;
mod rebuild_equivalence;
mod span_reads;
mod support;
