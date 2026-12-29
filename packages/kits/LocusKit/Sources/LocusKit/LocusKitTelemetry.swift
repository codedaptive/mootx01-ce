// LocusKitTelemetry.swift
//
// IntellectusLib self-report telemetry for LocusKit.
//
// Design notes:
//   - All emit functions call Intellectus.report(_:) with an @autoclosure.
//     When monitoring is disabled (the default), the autoclosure is NEVER
//     evaluated. Off-path cost: one Atomic<Bool> load + branch (~1 ns).
//     No lock on the off-path. No allocation. Results are byte-identical
//     to the non-telemetry path (telemetry is additive; the store's
//     functional return values are never affected).
//   - Write metrics use caller-supplied epoch seconds: drawer capture uses
//     the verb's threaded `now` (I-6, S-85); KGFact and tunnel adds use the
//     noun's `filedAt` (S-92). Query metrics sample wall clock inside the lazy
//     payload, only when monitoring is enabled (I-6 telemetry exemption,
//     R-139, S-93). Drawer capture and query `start`/`end` readings measure
//     duration only. IntellectusLib itself never reads a clock.
//   - Metric namespace: `locuskit.<noun>.<operation>` and
//     `locuskit.<noun>.<field>` — consistent with the synapsekit.* and
//     neuronkit.* naming used in sibling kits.
//   - Tags are kept small: `estate` (UUID string) identifies the estate.
//     Query metrics add a `query` tag; counts ride in the metric name (for
//     example `locuskit.drawer.query_result_count`) for funnel analysis.
//   - Each emit function has its own file, named after it:
//     emitDrawerCapture.swift, emitDrawerQuery.swift, emitKGFactAdd.swift,
//     emitKGFactQuery.swift, emitTunnelAdd.swift, emitGateAdmit.swift and
//     emitGateReject.swift. This file holds the design notes they share.
//
// Repository-owned dependencies use local package paths.

import Foundation
import IntellectusLib
