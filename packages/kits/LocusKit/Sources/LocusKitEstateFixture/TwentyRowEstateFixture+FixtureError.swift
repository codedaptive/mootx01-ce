import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {

    /// Raised when the generator refuses to run.
    public enum FixtureError: Error, CustomStringConvertible {
        /// The target path resolves inside the real data directory. This is a
        /// refusal, not a failure: see `assertNotProductionPath`.
        case refusesProductionPath(target: URL, dataDirectory: URL)
        /// A tier that must exist in the manifest was not produced.
        case incompleteManifest(String)

        public var description: String {
            switch self {
            case let .refusesProductionPath(target, dataDirectory):
                return """
                    TwentyRowEstateFixture refuses to write inside the real data \
                    directory. target=\(target.path) dataDirectory=\(dataDirectory.path). \
                    Generate into a caller-supplied temp directory instead.
                    """
            case let .incompleteManifest(detail):
                return "TwentyRowEstateFixture produced an incomplete manifest: \(detail)"
            }
        }
    }
}
