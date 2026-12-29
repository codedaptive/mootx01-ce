import PersistenceKit

extension PostgreSQLStorage {
    public func schemaLadderBase() -> SchemaLadderBase? { SchemaLadderBase(self) }
}
