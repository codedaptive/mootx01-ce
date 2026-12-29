// HarnessMemoryPaths.swift
//
// This file carries the Harness Memory Mode overview; each type listed under
// "Public surface" has a file of its own, named after it.
//
// Harness Memory Mode — routes Claude Code project memories into the
// MOOTx01 estate instead of writing to ~/.claude/projects/*/memory/.
//
// Enabling (`mootx01 enable harness-memory`) performs three changes:
//   (a) Disables Claude Code's harness auto-memory: sets "autoMemoryEnabled": false
//       in ~/.claude/settings.json. Verified key;
//       env alternative: CLAUDE_CODE_DISABLE_AUTO_MEMORY=1.
//   (b) Installs a PreToolUse hook that intercepts Write/Edit/MultiEdit targeting
//       ~/.claude/projects/*/memory/* — the hook POSTs the write body to the
//       estate daemon and denies the disk write with a teaching message. If the
//       daemon is unreachable it allows the write (losing the memory is worse
//       than a temporary stray file; re-running enable sweeps stragglers).
//   (c) Merges a sentinel-marked block into ~/.claude/CLAUDE.md so every
//       session knows to use moot_file_memory / moot_memory_search directly.
//
// Disabling reverses (a)-(c) and offers to restore estate memories back to disk.
//
// Public surface:
//   HarnessMemoryPaths     — URLs for hook dir, CLAUDE.md, projects root
//   HarnessMemorySettings  — settings.json hook + auto-memory merge/remove (pure)
//   HarnessMemoryCLAUDE    — CLAUDE.md sentinel block merge/remove (pure)
//   HarnessMemoryHook      — hook script content + install/remove
//   DaemonClient           — protocol for estate HTTP calls (mockable in tests)
//   HarnessMemoryRecord    — estate memory record returned by list queries
//   LiveDaemonClient       — live JSON-RPC 2.0 over HTTP implementation
//   DaemonError            — errors from daemon communication
//   IngestResult           — per-file outcome from the ingest walker
//   HarnessMemoryFrontMatter: front matter `metadata:` line inject / strip (pure);
//                            carries moot_memory_id and moot_generated_index
//   RestoreResult          — per-file outcome from restore on disable
//   HarnessMemoryIngest    : ingest walker: file → confirm write → delete source;
//                            a restored file is matched to its estate row by id
//   HarnessMemoryRestore   : restore: estate → disk, id carried in front matter,
//                            estate rows left untouched; a marked MEMORY.md index
//                            is generated per slug when no captured one exists
//
// Observability metric names reserved for ObserverSink wiring:
//   harness.capture.count         — captures by hook-capture command per session
//   harness.ingest.filed.count    — memories filed during ingest walker
//   harness.ingest.removed.count  — source files removed after confirmed write
//   harness.restore.count         — files written back to disk on disable
//   harness.ingest.matched.count: restored files whose row still holds the content (re-enable)
//   harness.hook.fire.rate        — hook fire rate over time (teaching-decay curve)

import Foundation

/// Path constants for harness-memory feature files.
/// All functions are pure path math — no filesystem access.
public enum HarnessMemoryPaths {

    /// Directory where the capture hook script lives.
    /// (`<home>/.mootx01/hooks/`)
    public static func hooksDirURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent(".mootx01", isDirectory: true)
            .appendingPathComponent("hooks", isDirectory: true)
    }

    /// Absolute path of the capture hook shell script.
    /// (`<home>/.mootx01/hooks/capture-harness-memory.sh`)
    public static func hookScriptURL(homeDirectory: URL) -> URL {
        hooksDirURL(homeDirectory: homeDirectory)
            .appendingPathComponent("capture-harness-memory.sh", isDirectory: false)
    }

    /// `~/.claude/CLAUDE.md` — the global Claude Code instructions file
    /// where the memory-governance sentinel block is merged.
    public static func globalCLAUDEMDURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent(".claude", isDirectory: true)
            .appendingPathComponent("CLAUDE.md", isDirectory: false)
    }

    /// `~/.claude/projects/` — root of Claude Code per-project data directories.
    public static func claudeProjectsURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent(".claude", isDirectory: true)
            .appendingPathComponent("projects", isDirectory: true)
    }

    static func memoryDirURL(projectsURL: URL, slug: String) -> URL {
        projectsURL
            .appendingPathComponent(slug, isDirectory: true)
            .appendingPathComponent("memory", isDirectory: true)
    }

    static func isHiddenOrTraversal(_ name: String) -> Bool {
        name.hasPrefix(".") || name.contains("..")
    }
}
