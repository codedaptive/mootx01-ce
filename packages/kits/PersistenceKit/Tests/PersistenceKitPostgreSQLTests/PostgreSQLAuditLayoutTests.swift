import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

@Suite("PostgreSQL audit layout: the hlc_packed layout is refused")
struct PostgreSQLAuditLayoutTests: AuditLayoutFixtures {}
