// StorageEvent.swift
//
// The kind of row change a StorageObserver reports.

import Foundation

public enum StorageEvent: Sendable, Hashable {
    case insert
    case update
    case delete
}
