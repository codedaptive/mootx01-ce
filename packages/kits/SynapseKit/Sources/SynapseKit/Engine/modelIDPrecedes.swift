import Foundation

/// True when `a` sorts before `b` in UTF-8 byte order, the model ordering both
/// ports use. Swift's own `String` ordering is by Unicode canonical
/// equivalence, which agrees with byte order for ASCII model IDs and not in
/// general.
func modelIDPrecedes(_ a: String, _ b: String) -> Bool {
    a.utf8.lexicographicallyPrecedes(b.utf8)
}
