// ConformanceRunner+RowKeyFixturePath.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// Which row store a row-key fixture writes through. `.pooled` is the storage's own row
    /// store. `.transaction` runs the same statements in one transaction that commits when
    /// they finish, which is the store PostgreSQL's transaction path uses. Its changes arrive
    /// after COMMIT, so the fixtures' waits are the same on both paths.
    public enum RowKeyFixturePath: Sendable, Hashable {
        case pooled
        case transaction
    }
}
