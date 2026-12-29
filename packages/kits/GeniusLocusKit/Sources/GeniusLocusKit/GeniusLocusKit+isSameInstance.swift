import PersistenceKit

extension GeniusLocusKit {
    package static func isSameInstance(_ lhs: any Storage, _ rhs: any Storage) -> Bool {
        guard type(of: lhs) is AnyClass, type(of: rhs) is AnyClass else { return false }
        return (lhs as AnyObject) === (rhs as AnyObject)
    }
}
