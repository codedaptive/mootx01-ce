import PersistenceKit

extension FaultingStorage {
    public func schemaLadderBase() -> SchemaLadderBase? { inner.schemaLadderBase() }
}
