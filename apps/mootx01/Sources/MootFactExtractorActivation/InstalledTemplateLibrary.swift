import FactExtractionKit
import FactExtractionKitProviders
import Foundation

/// The template library of the selector package the estate's settings name
/// (`fact_extraction.selector_package` in `config.json`), for `mootx01 upgrade`
/// to re-project stored template facts against (CONTRACT C15).
public enum InstalledTemplateLibrary {
    /// The configured package's library, loaded as the activation loads it
    /// (`SelectorTemplatePackage.installedLibrary(directory:)`); nil when no
    /// selector package is configured.
    ///
    /// - Throws: when the configuration is invalid or the package or its
    ///   library is refused; the upgrade then leaves stored facts unchanged.
    public static func load(settingsDirectory: URL) throws -> FactTemplateLibrary? {
        guard let directory = try ArcticSelectorConfiguration.directory(settingsDirectory: settingsDirectory) else { return nil }
        return try SelectorTemplatePackage.installedLibrary(directory: directory)
    }
}
