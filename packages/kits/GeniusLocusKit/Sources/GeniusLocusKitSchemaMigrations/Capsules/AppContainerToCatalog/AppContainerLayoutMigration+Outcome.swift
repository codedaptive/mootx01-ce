#if GLK_MIGRATION_APP_CONTAINER_TO_CATALOG
// App-container layout → catalog-layout migration capsule.
//
// Apple app builds that predate the estate catalog (macOS and iOS) keep their
// one estate at `<Application Support>/mootx01/mootx01.sqlite` inside the app's
// container, a path the app computes itself. The estate catalog places the same
// estate at `<configuration>/databases/default/estate.sqlite`, where the
// configuration directory is computed from the same container home. Without
// this capsule, the first catalog open creates an empty default estate and the
// user's memory appears to vanish. The app runs this before its first open of
// the registered default record.
//
// What the capsule does:
//   1. Looks for the legacy database at `<Application Support>/mootx01/
//      mootx01.sqlite`. Absent means nothing to do: a fresh install, or an
//      app already migrated.
//   2. Refuses when the legacy database AND the record's database both
//      exist. Two estates claiming the default slot is the user's decision,
//      never a guess; nothing is touched.
//   3. Otherwise moves the estate's Keychain key to the account of the new
//      database path (`EstateOpenPosture.relocateKey`): the key is looked up
//      by a hash of the file's path, so an encrypted estate moved without
//      its key would fail closed on its next open. The key goes first so an
//      interrupted run resumes with the key already in place. When a
//      different key is held for the new path, this step refuses by throwing,
//      before any directory or file is touched; equal keys go on.
//   4. Then renames the legacy files into the record's directory under the
//      catalog's names: `mootx01.sqlite-wal` → `estate.sqlite-wal`,
//      `mootx01.sqlite-shm` → `estate.sqlite-shm`, and the main database
//      LAST (`mootx01.sqlite` → `estate.sqlite`). Same volume, so each
//      rename is atomic and no bytes are copied. The legacy layout has no
//      queue or vector sidecar, so these three files are the whole estate.
//   5. Removes the legacy `mootx01` folder if it is now empty. Best effort;
//      a folder holding anything else is left alone.
//
// Why the main database moves last: a crash mid-move leaves the legacy
// database in place with its sidecars already across. The next run sees the
// legacy database present and the record's database absent, so it resumes,
// skipping every sidecar that is not at the source, and finishes with the
// database.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

extension AppContainerLayoutMigration {
    /// What one run did.
    public enum Outcome: Sendable, Equatable {
        /// No legacy database in the container, or the record is not the
        /// registered default estate. Nothing touched.
        case nothingToMove
        /// The named legacy files (basenames, in move order) now sit in the
        /// record's directory under the catalog's names.
        case moved(files: [String])
        /// Both the legacy database and the record's database exist. Nothing
        /// touched; the user decides which estate is the default.
        case refused(legacy: URL, catalog: URL)
    }
}
#endif
