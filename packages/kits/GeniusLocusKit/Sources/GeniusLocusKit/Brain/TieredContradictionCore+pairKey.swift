import Foundation
import LocusKit
import SubstrateML

extension TieredContradictionCore {
    /// Case-canonical unordered drawer-pair key.
    ///
    /// BOTH IDs are lowercased before ordering and joining. Stored keys are
    /// lowercase, but UUID strings reach this function in either case, so an
    /// uncanonicalized key would not match them. Canonicalizing case here means
    /// the same logical pair keys identically across ports and across tiers (a
    /// tier-1 key built from sweep sourceDrawerIDs matches a tier-2/3 key built
    /// from hydrated drawer IDs regardless of how either surface cased the UUID).
    ///
    /// Deliberately DISTINCT from `GeniusLocusKit.pairKey`, which is
    /// case-sensitive and already baked into settled-tunnel dedup and
    /// accepted-supersession matching — changing that key's semantics
    /// is a separate blast radius. This key exists only inside tiered
    /// reports and their assembly.
    public static func pairKey(_ a: String, _ b: String) -> String {
        let la = a.lowercased()
        let lb = b.lowercased()
        return la < lb ? "\(la)||\(lb)" : "\(lb)||\(la)"
    }

    /// Order an endpoint pair to match `pairKey`'s canonical ordering:
    /// case-insensitively smaller first; ties (IDs differing only by
    /// case) fall back to the raw comparison so the order is still
    /// total and deterministic.
    public static func orderedPair(_ x: String, _ y: String) -> (a: String, b: String) {
        let lx = x.lowercased()
        let ly = y.lowercased()
        if lx == ly { return x <= y ? (x, y) : (y, x) }
        return lx < ly ? (x, y) : (y, x)
    }
}
