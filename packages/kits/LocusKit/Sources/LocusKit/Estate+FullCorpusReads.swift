import Foundation

extension Estate {

    // MARK: - Unfiltered full-corpus reads (recall surface)

    /// All proposals estate-wide, ordered by `filedAt` ascending.
    /// Estate-level pass-through over `DrawerStore.allProposals`.
    public func allProposals() async throws -> [Proposal] {
        try await store.allProposals()
    }

    /// All non-tombstoned associations estate-wide, ordered by `filedAt`
    /// ascending. Estate-level pass-through over `DrawerStore.allAssociations`.
    public func allAssociations() async throws -> [Association] {
        try await store.allAssociations()
    }

    /// All non-tombstoned learned references estate-wide, ordered by
    /// `filedAt` ascending. Estate-level pass-through
    /// over `DrawerStore.allLearnedReferences`.
    public func allLearnedReferences() async throws -> [LearnedReference] {
        try await store.allLearnedReferences()
    }

    /// All kg-facts estate-wide in the RowState Cluster-A (active) set, the
    /// declared raws 0-3 (`DeclaredStateRaws.currentlyBelieved`), ordered by
    /// `filedAt` ascending. Estate-level pass-through over `DrawerStore.allKGFacts`.
    public func allKGFacts() async throws -> [KGFact] {
        try await store.allKGFacts()
    }

    /// Active kg-facts with optional subject and/or sourceDrawerID equality predicates
    /// pushed into SQL. When both parameters are nil this is equivalent to
    /// `allKGFacts()`. Delegates to `DrawerStore.kgFacts(subjectEq:sourceDrawerIDEq:)`.
    public func kgFacts(subjectEq: String? = nil, sourceDrawerIDEq: String? = nil) async throws -> [KGFact] {
        try await store.kgFacts(subjectEq: subjectEq, sourceDrawerIDEq: sourceDrawerIDEq)
    }

    /// All kg-facts estate-wide regardless of lifecycle state — active AND
    /// retired — ordered by `filedAt` ascending. Estate-level pass-through
    /// over `DrawerStore.allKGFactsIncludingRetired`.
    public func allKGFactsIncludingRetired() async throws -> [KGFact] {
        try await store.allKGFactsIncludingRetired()
    }

    /// All non-tombstoned diary entries estate-wide, ordered by `filedAt`
    /// ascending. Estate-level pass-through over `DrawerStore.allDiaryEntries`.
    public func allDiaryEntries() async throws -> [DiaryEntry] {
        try await store.allDiaryEntries()
    }

    // MARK: - Node-tree name resolution

    /// Resolve parentNodeId UUIDs to display-name pairs (wing, room).
    /// Higher kits call this to obtain display names after node-tree integrity
    /// removed them from the Drawer struct. Each id is matched in every
    /// stored spelling and answered under the spelling supplied
    /// (`DrawerStore.resolveNodeNames`).
    public func resolveNodeNames(
        parentNodeIds: [String]
    ) async throws -> [String: (wing: String, room: String)] {
        try await store.resolveNodeNames(parentNodeIds: parentNodeIds)
    }
}
