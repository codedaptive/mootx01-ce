// reopenWiringInstant.swift
// The `now` that `reopenAndWire` passes to `wireSubstores`.

import Foundation

/// The wiring instant: a fixed value, so the reopen reads no clock.
let reopenWiringInstant = Date(timeIntervalSince1970: 1_790_000_100)
