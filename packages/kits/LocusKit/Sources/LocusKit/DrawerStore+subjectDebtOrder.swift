import PersistenceKit

extension DrawerStore {
    static let subjectDebtOrder = [
        OrderClause(column: Column(table: "drawers", name: "eventTime"), direction: .ascending),
        OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending),
    ]
}
