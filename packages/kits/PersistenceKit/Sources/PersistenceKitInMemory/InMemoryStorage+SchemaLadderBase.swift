import PersistenceKit

extension InMemoryStorage {
    public func schemaLadderBase() -> SchemaLadderBase? { SchemaLadderBase(self) }
}
