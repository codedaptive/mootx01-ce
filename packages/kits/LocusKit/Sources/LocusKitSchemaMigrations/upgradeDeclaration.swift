import LocusKit
import PersistenceKit

func upgradeDeclaration(through version: Int) -> SchemaDeclaration {
    let current = LocusKitSchema.schema
    return SchemaDeclaration(kitID: current.kitID, version: version, tables: current.tables,
        indices: version == current.version ? current.indices : [], migrations: locusKitSchemaLadder)
}
