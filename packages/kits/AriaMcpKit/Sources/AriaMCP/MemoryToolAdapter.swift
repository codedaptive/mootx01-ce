// MemoryToolAdapter.swift
//
// Anthropic memory_20250818 tool adapter.
//
// Registers a single `memory` tool on the MCP surface that matches
// Anthropic's memory tool contract exactly. Six commands dispatch to
// existing ARIA estate verbs. See the journal entry for the full design.
//
// This file holds the adapter's file-scope constants: one family, shared by
// the `ToolDispatcher+Memory*.swift` files.

import MootProductIdentity
import OSLog

let memLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "AriaMCP.MemoryToolAdapter")

/// The dedicated wing for memory-tool-managed content.
let memoryAdapterWing = "memories"
/// Maximum file content size (100 KB).
let maxFileSize = 100 * 1024
/// The virtual filesystem root.
let memoriesRoot = "/memories"
