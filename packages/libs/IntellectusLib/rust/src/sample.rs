// sample.rs
//
// StatSample — the telemetry datum.
//
// Design notes:
//   - Timestamps (ts) are caller-supplied epoch seconds (f64). Never
//     read a clock inside IntellectusLib. Determinism is required.
//   - Both variants are Clone + Send + Sync so they can be forwarded
//     across thread boundaries.
//   - The tag map is a HashMap<String, String>: arbitrary string key-value context.
//   - nounType is i64 (matching the NounType ordinal in SubstrateTypes).
//     Passed as plain integer here to keep this crate zero-dependency;
//     callers cast their NounType to i64 at the call site.

use std::collections::HashMap;

/// The substrate verb class carried by the `Event` variant of [`StatSample`]:
/// the verb that triggered an estate event (SPEC §4.2).
///
/// `Capture` corresponds to a caller-driven write (the nine-verb
/// `capture` and its close relatives). `Think` corresponds to a
/// substrate-driven autonomous transition (Brain layer).
///
/// `as_str` returns the fixed lowercase tag for each kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventKind {
    /// Caller-driven write verb — capture and close relatives.
    Capture,
    /// Substrate-driven autonomous transition — Brain layer.
    Think,
}

impl EventKind {
    /// The canonical lowercase string tag for this kind.
    pub fn as_str(&self) -> &'static str {
        match self {
            EventKind::Capture => "capture",
            EventKind::Think => "think",
        }
    }
}

/// A single telemetry observation: either a `Metric` (a named
/// floating-point measurement with optional string tags) or an `Event`
/// (an estate lifecycle event, SPEC §4.2).
///
/// `PartialEq` is value equality over every field: two samples are equal
/// when they are the same variant with equal field values. `Eq` is not
/// derived because the `f64` fields (`value`, `ts`) would make equality
/// non-reflexive for NaN.
#[derive(Debug, Clone, PartialEq)]
pub enum StatSample {
    /// A named floating-point measurement with optional string tags.
    ///
    /// - `name`:  Dot-separated metric name.
    /// - `value`: The measured quantity (count, duration, rate, …).
    /// - `tags`:  Arbitrary string key-value context.
    /// - `ts`:    Caller-supplied epoch seconds. Never read a clock here.
    Metric {
        name: String,
        value: f64,
        tags: HashMap<String, String>,
        ts: f64,
    },

    /// The `Event` variant: an estate lifecycle event (SPEC §4.2).
    ///
    /// - `kind`:       The verb kind (`Capture` or `Think`).
    /// - `noun_type`:  The NounType ordinal from SubstrateTypes (i64).
    /// - `row_id`:     The row UUID string.
    /// - `estate`:     The estate identifier string.
    /// - `ts`:         Caller-supplied epoch seconds.
    Event {
        kind: EventKind,
        noun_type: i64,
        row_id: String,
        estate: String,
        ts: f64,
    },
}

impl StatSample {
    /// Construct a `Metric` sample.
    pub fn metric(
        name: String,
        value: f64,
        tags: HashMap<String, String>,
        ts: f64,
    ) -> Self {
        StatSample::Metric { name, value, tags, ts }
    }

    /// Construct an `Event` sample.
    pub fn event(
        kind: EventKind,
        noun_type: i64,
        row_id: String,
        estate: String,
        ts: f64,
    ) -> Self {
        StatSample::Event { kind, noun_type, row_id, estate, ts }
    }

    /// The sample timestamp in caller-supplied epoch seconds, regardless of variant.
    pub fn ts(&self) -> f64 {
        match self {
            StatSample::Metric { ts, .. } => *ts,
            StatSample::Event { ts, .. } => *ts,
        }
    }
}
