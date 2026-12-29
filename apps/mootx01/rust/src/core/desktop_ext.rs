//! core/desktop_ext.rs — index of the Claude Desktop extension installer;
//! the pieces live in `core/desktop_ext/`.
//!
//! Install mootx01 as a Claude Desktop extension — Desktop's equivalent of a
//! plugin. Desktop does NOT read a plugin directory or a settings file; it
//! discovers extensions from its OWN registry inside the Claude data dir. A
//! `.mcpb` double-click writes three things, and this reproduces them
//! programmatically so `mootx01 install` wires Desktop with no manual step:
//!
//!   1. `Claude Extensions/<id>/manifest.json`      — the unpacked manifest
//!   2. `extensions-installations.json` `<id>` entry — the registry record
//!   3. `Claude Extensions Settings/<id>.json`       — `{"isEnabled": true}`
//!
//! The registry `source` is `"local"` and `signatureInfo` is unsigned — both
//! accepted for sideloaded extensions. The manifest's `mcp_config.command` is
//! the real installed binary path, resolved at install time, so nothing is
//! hardcoded. This is the Rust install vertical, which ships on Windows; the
//! Claude data dir is resolved from the client's config path (MSIX Store or
//! Win32 location on Windows). The macOS vertical is Swift; this module mirrors
//! `MootInstallerCore/ClaudeDesktopExtension.swift` byte-for-byte in behavior.

mod extension_id;
mod install;

pub use extension_id::EXTENSION_ID;
pub use install::install;
