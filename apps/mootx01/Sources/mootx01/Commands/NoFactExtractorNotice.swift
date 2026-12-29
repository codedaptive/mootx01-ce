// NoFactExtractorNotice.swift
//
// The no-fact-extractor notice (ARIA_MCP_SPEC § 8.5.3): while the estate's
// `fact_extraction` preference is on, each build of the fact extractor that
// finds none prints one notice on stderr that no extractor is available, so
// signal 14 is inactive. `dream` builds once per run; `drain`'s fact step builds
// once (with no resolved executable only an Apple selection builds) and prints
// the notice when the preference is on and none was found. While the
// preference is off, nothing is printed.

import GeniusLocusKit

enum NoFactExtractorNotice {

    /// The stderr line for one build of the fact extractor by `command`, or nil
    /// when the master setting is off or the build found an extractor. The gate
    /// is the one `FactExtractorBuilder.build` uses: only `.on` builds.
    static func line(command: String, masterSetting: EstatePreferenceValue, extractorBuilt: Bool) -> String? {
        guard masterSetting == .on, !extractorBuilt else { return nil }
        return "mootx01 \(command): fact extraction is on but no extractor is available, so signal 14 is inactive"
    }
}
