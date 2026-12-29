import CorpusKit

/// Passes only for an attached engine indexing whole content, the one corpus
/// mode GeniusLocusKit serves: its recall hydrates corpus hits as Drawer IDs.
/// Any other pair throws `corpusModeViolation` carrying the values given.
///
/// Compares with `==` rather than switching: the passage index unit is
/// compiled only under CorpusKit's StandalonePassages trait, which this build
/// does not enable, so a switch could not name it.
func requireAttachedWholeContent(mode: CorpusOperatingMode, indexUnit: CorpusIndexUnitPolicy) throws {
    guard mode == .attached, indexUnit == .wholeContent else {
        throw GeniusLocusKitError.corpusModeViolation(mode: mode, indexUnit: indexUnit)
    }
}
