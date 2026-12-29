import Foundation

extension WorkerResourceClass: Comparable {
    public static func < (lhs: Self, rhs: Self) -> Bool {
        let order: [Self: Int] = [.mobile: 0, .desktop: 1, .server: 2]
        return order[lhs]! < order[rhs]!
    }
}
