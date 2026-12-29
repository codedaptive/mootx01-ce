// ScorerRefusal.swift
//
// The error RecordingRefusingScorer throws.

/// The error the recording double throws. The recipe treats any thrown
/// scorer error as "learned provider failed" and takes the fallback.
struct ScorerRefusal: Error {}
