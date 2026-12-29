import Foundation
import CorpusKit
import PersistenceKitSQLite

/// One device: a standalone Corpus over its own on-disk SQLite estate.
public struct Device {
    public let url: URL
    public let storage: SQLiteStorage
    public let corpus: Corpus
}
