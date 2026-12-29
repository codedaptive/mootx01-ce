// SlotLongInactivityWindow.swift
//
// The long-inactivity eviction window of the slot registry (SlotTable).
//
// The slot time windows (this one and SlotGhostWindow) define when a slot
// becomes eligible for eviction. They are named public constants, not magic
// literals, so that:
//
//   1. Tests can exercise both the happy path (slot just inside the window)
//      and the eviction path (slot just outside) without sleep() calls.
//   2. The reason for each value sits beside its definition.
//   3. A tuning change touches one line, not every literal in the code.

import Foundation

/// 30 days in seconds.
///
/// A slot whose `lastActiveHLC` physical-time component is more than 30 days
/// behind wall-clock is considered long-inactive and eligible for normal
/// eviction. 30 days was chosen to balance two competing concerns:
///
///  - A machine on a month-long holiday should not lose its slot; shorter
///    windows would evict it on the device's first reconnect, forcing an
///    unnecessary re-enroll and a brief collision window.
///  - A decommissioned machine should eventually free its slot so the estate
///    does not accumulate phantom registry entries that block new devices
///    from enrolling.
public let SlotLongInactivityWindow: TimeInterval = 30 * 24 * 60 * 60   // 30 days
