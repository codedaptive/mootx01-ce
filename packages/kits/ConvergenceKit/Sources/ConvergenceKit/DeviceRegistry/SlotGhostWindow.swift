// SlotGhostWindow.swift
//
// The ghost fast-path eviction window of the slot registry (SlotTable).
// SlotLongInactivityWindow.swift explains why the windows are named constants.

import Foundation

/// 1 hour in seconds.
///
/// A slot that was claimed but has NEVER sent a heartbeat
/// (`lastActiveHLC == HLC.zero`) is a "ghost": the device minted a
/// local provisional claim but never completed enrollment into the shared
/// CloudKit registry. Ghost slots occupy a registry entry for zero benefit;
/// other devices cannot use that slot number while the ghost entry exists.
///
/// A ghost whose `claimedAt` is more than `SlotGhostWindow` old is eligible
/// for fast-path eviction. 1 hour was chosen as a generous allowance for slow
/// devices, background-restricted processes, and flaky CloudKit connectivity
/// on first enrollment.
///
/// Fast-path is checked before the long-inactivity path so ghost slots are
/// freed quickly rather than waiting 30 days.
public let SlotGhostWindow: TimeInterval = 60 * 60   // 1 hour
