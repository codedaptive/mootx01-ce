// EideticLib+Warm.swift

import LatticeLib

extension EideticLib {

    /// Loads LatticeLib's FDC artifacts and word-class table now, so the
    /// first `lookup` does not pay for them.
    ///
    /// The first `FDC.isAvailable` read in a process parses the pinned
    /// lexicon, frame, signatures and semantic ranker (about 13 MB of
    /// bundled JSON and model data): seconds when idle, tens of seconds
    /// under load. The word-class table (`WordClassTableCache`) is a
    /// separate static, read from disk the first time the tagger runs.
    /// `warm()` pays both costs on the calling thread and returns.
    ///
    /// LatticeLib has no public call that loads the table on its own:
    /// `WordClassTableCache.version` reads only the swap counter, not the
    /// snapshot. So `warm()` runs one non-recording encode of a fixed word
    /// (`warmUpWord`), which tokenizes and tags it and so reads the table.
    /// The word is in the bundled table's noun list, so the tagger answers
    /// from the table and never reaches the HMM novel-token path; and the
    /// encode is non-recording, so LatticeLib's novel-token cache (whose
    /// initialiser reads `LATTICE_POOL_DIR`) is not touched. No caller
    /// term is read and nothing reaches estate data. The HMM tagger model
    /// stays lazy: it loads on the first novel token.
    ///
    /// Idempotent: each load runs once per process; later calls repeat one
    /// table-resident encode and return. The call blocks, so run it off
    /// the Swift cooperative pool, for example on
    /// `DispatchQueue.global(qos: .utility)`.
    ///
    /// Terminates with `fatalError` if the bundled FDC artifacts did not
    /// load, exactly as `lookup` does (crash loud on missing artifacts).
    public static func warm() {
        guard FDC.isAvailable else {
            fatalError(
                "EideticLib: FDC artifacts failed to load — " +
                "build/configuration error. The bundled canon is missing " +
                "from this binary. No anchor can be produced. Fix the build."
            )
        }
        // The answer is discarded: the call exists for its side effect of
        // initialising `WordClassTableCache`. See `warmUpWord`.
        _ = FDC.encodeAnchor(warmUpWord, recordNovel: false)
    }

    /// The word `warm()` encodes to load the word-class table. "water" is in
    /// the bundled `WordClassTable.json` noun list (and not in the verb
    /// list), so tagging it is a table hit: no HMM run, no novel token.
    /// It is plain prose, so no code-content shortcut skips the tagger.
    static let warmUpWord = "water"
}
