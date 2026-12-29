import Foundation

/// The ids the router and the finder package name: template, variant, group
/// and seed directory names. Each is one or more of `a`-`z`, `0`-`9` and `_`,
/// checked byte by byte, so both ports compare them the same way (Swift
/// `String` equality is canonical equivalence, Rust's is bytes) and no two
/// ids name one directory on a case-insensitive volume. Rust:
/// `is_router_id`.
public enum FactRouterID {
    public static func valid(_ id: String) -> Bool {
        !id.isEmpty && id.utf8.allSatisfy { ($0 >= 0x61 && $0 <= 0x7a) || ($0 >= 0x30 && $0 <= 0x39) || $0 == 0x5f }
    }
}
