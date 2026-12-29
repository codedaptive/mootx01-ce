// OrderClause.swift

import Foundation

public struct OrderClause: Sendable {
    public let column: Column
    public let direction: OrderDirection

    public init(column: Column, direction: OrderDirection = .ascending) {
        self.column = column
        self.direction = direction
    }
}
