// CorpusLog.swift
//
// The CorpusKit OSLog logger, `corpusLog`.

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

/// CorpusKit OSLog logger (category "CorpusKit").
///
/// Logs store errors so they are never swallowed; its callers are
/// `Corpus.reindex`, `Corpus.reembedChunks` and `Corpus.resolveProvider`.
/// Declared at file scope to avoid repeated Logger construction on the hot path
/// (Logger init is not free on older OS versions).
let corpusLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")
