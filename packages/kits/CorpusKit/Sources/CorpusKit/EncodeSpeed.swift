// EncodeSpeed.swift
//
// The `EncodeSpeed` enum: the encode speed a corpus ingest drain runs its embedding work at.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

/// The encode SPEED a corpus's ingest drain runs its embedding work at — the
/// user/AI-declared QoS. This is the SPEED axis ONLY; the write strategy (bulk
/// transaction vs stream) is chosen automatically by source size, never by this
/// setting.
public enum EncodeSpeed: Sendable {
    /// Push the cores: the embed fan-out uses all logical cores. Default — the
    /// user is waiting for content to become searchable.
    case foreground
    /// Yield to the machine: the embed fan-out is capped to ~a quarter of cores,
    /// for very large imports where draining hard would saturate the host.
    case background
}
