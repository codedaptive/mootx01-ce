import PersistenceKit

extension GeniusLocusKit {

    /// The database a step-0 check reads, which words its refusals.
    enum ProvisionedDatabase: String {
        case source, backing

        /// The token's name in the refusal for a token minted for another
        /// database.
        var tokenName: String {
            switch self {
            case .source: "the new-database token"
            case .backing: "the backing new-database token"
            }
        }
    }

    /// `provision`'s check of one database against its token, read only, in
    /// order: a stamp read that fails, then any stamp, then an identity that
    /// cannot be computed, then a token minted for another database is
    /// refused with `underlyingEstateFailure`.
    static func admitNewDatabase(
        _ token: NewEstateDatabase, storage: any Storage, as database: ProvisionedDatabase
    ) async throws {
        let role = database.rawValue
        let found: EstateFormatVersion?
        do { found = try await EstateFormatStore(storage: storage).readIfPresent() }
        catch {
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "\(role) database could not be classified: \(error)")
        }
        if let found {
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "\(role) database is not new: stamped \(found)")
        }
        let matches: Bool
        do { matches = try token.isFor(storage) }
        catch {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "\(role) database cannot be matched to the new-database token: \(error)")
        }
        guard matches else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "\(database.tokenName) was minted for another database")
        }
    }

    static func backingIsNew(
        _ backing: EstateBackingStorage?, source: any Storage
    ) async throws -> Bool {
        guard let backing, !isSameInstance(backing.storage, source) else { return true }
        if let token = backing.newDatabase {
            try await admitNewDatabase(token, storage: backing.storage, as: .backing)
            return true
        }
        let state: EstateDatabaseState
        do { state = try await EstateDatabaseClassifier.classify(storage: backing.storage) }
        catch {
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "backing database could not be classified: \(error)")
        }
        switch state {
        case .new: return true
        case .stamped(.current): return false
        default:
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "backing database is neither new nor current: \(state)")
        }
    }
}
