// CorpusIngestLog.swift
//
// The Corpus ingest pipeline's logger.

import MootProductIdentity
import OSLog

/// CorpusKit ingest-pipeline logger (category "CorpusKit"). Declared at file
/// scope so the drain worker does not reconstruct a Logger on every pass.
let corpusIngestLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "CorpusKit")
