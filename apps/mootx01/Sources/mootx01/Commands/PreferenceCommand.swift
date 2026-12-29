// PreferenceCommand.swift
//
// Estate-wide preferences through the catalog: the USER-OWNED on/off
// switches `EstatePreferenceKey` enumerates, each a row of the estate
// preferences table holding the plain string `on` or `off`, read as its
// default when absent;
// the fact chain's four rows of the estate preferences table
// (`fact_extraction.judge` on|off, `fact_extraction.threshold_mode`
// bins|curves, `fact_extraction.receipt_bypass` on|off,
// `fact_extraction.extractor_unit` gpu|neural_engine), read as `default` when
// unset (the receipt bypass is then off, the extractor unit gpu); and the per-kind quality levels
// (`fact_extraction.level.<kind>` 95|90|85|80|75, one per fact kind), read as
// 90 when unset.
//
//   preference list                 every key with its current value
//   preference get <key>            one key's current value
//   preference set <key> on|off     write a key, then print it read back
//
// `--db <value>` selects the estate the way `db` does: a bare name is a
// registered estate, a pathname attaches a transient one; absent means the
// active estate. Each subcommand opens the estate for exactly one operation
// and closes it before returning.
//
// No daemon restart follows a `set`: every reader of a switch consults the
// table row at fire time, so the resident daemon sees the new value on its
// next pass. The fact_extraction rows (the three chain rows and the quality
// levels) are read when the daemon builds its fact extractor (at start, and at
// each off-to-on edge of fact_extraction).

import ArgumentParser
import Foundation
import ModelRuntimeKit
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootInstallerCore
import MootEstateOpen
import PersistenceKit
import PersistenceKitSQLite

struct PreferenceCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "preference",
        abstract: "Read or set an estate-wide preference.",
        discussion: """
        Keys: \(allowedKeyList)
        Values: on, off for the switches; fact-extraction takes on or off and reads off until set; fact_extractor takes nuextract or apple; fact_extraction.judge takes on or off, fact_extraction.threshold_mode bins or curves, fact_extraction.receipt_bypass on or off and fact_extraction.extractor_unit gpu or neural_engine; fact_extraction.level.<kind> takes 95, 90, 85, 80 or 75 for one fact kind (the finder templates: \(FactQualityLevelSetting.kinds.joined(separator: ", "))). A key that has never been set reads as its default (on; off for chest_contradiction_candidates and chest_recall_diversity; nuextract for fact_extractor; `default` for the two fact_extraction stage rows, which then follow the installed package; `default` for fact_extraction.receipt_bypass, which is then off; `default` for fact_extraction.extractor_unit, which is then gpu; 90 for a quality level).
        """,
        subcommands: [
            PreferenceListCommand.self,
            PreferenceGetCommand.self,
            PreferenceSetCommand.self,
        ]
    )
}
