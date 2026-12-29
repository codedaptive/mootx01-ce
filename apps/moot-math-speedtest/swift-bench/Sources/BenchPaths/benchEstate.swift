// BenchPaths/benchEstate.swift
//
// The estate tag ml-bench writes into its algorithm calls. It lives in the
// BenchPaths library so each executable and the test target share one
// definition.

/// The estate tag every ml-bench algorithm call carries.
///
/// Telemetry stays off because Intellectus is disabled by default, so the tag
/// is only a label on the call and is not routed anywhere.
public let benchEstate = "bench"
