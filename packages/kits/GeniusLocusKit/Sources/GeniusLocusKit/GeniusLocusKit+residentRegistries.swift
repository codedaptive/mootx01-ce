import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Close-path completeness audit

internal extension GeniusLocusKit {

    /// The names of every per-estate registry that still holds an entry for
    /// `handle`, sorted for a stable diff.
    ///
    /// `close` must leave this empty. Handles are equal across reopens
    /// (`EstateHandle.estateUUID` comes from the manifest, so it is a property
    /// of the substrate rather than of the open), which means any registry
    /// entry left behind is resolvable by the NEXT open of the same estate as
    /// state the caller never registered.
    ///
    /// Implemented by reflecting over the actor's stored properties and
    /// selecting those that are `EstateHandle`-keyed dictionaries, so the audit
    /// covers registries that did not exist when it was written. Reflection is
    /// acceptable here because this is a diagnostic read on a cold path — the
    /// close-completeness test — never a hot recall path.
    func residentRegistries(for handle: EstateHandle) -> [String] {
        Mirror(reflecting: self).children.compactMap { child in
            guard let label = child.label,
                  let registry = child.value as? any EstateKeyedRegistry,
                  registry.holdsEntry(for: handle)
            else { return nil }
            return label
        }
        .sorted()
    }

    /// The names of every per-estate registry declared on the actor, sorted.
    ///
    /// The completeness test asserts this is non-empty and that the registries
    /// it managed to populate are a meaningful share of it, so the test cannot
    /// quietly degrade into asserting emptiness over an empty set.
    func declaredRegistryNames() -> [String] {
        Mirror(reflecting: self).children.compactMap { child in
            guard let label = child.label,
                  child.value is any EstateKeyedRegistry
            else { return nil }
            return label
        }
        .sorted()
    }
}
