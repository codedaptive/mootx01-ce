// Intent-atom layer (distill_plus_converter.py): the normalized terms of an atom.

import Foundation

/// Returns the set of normalized terms for an atom's text.
func atomTerms(_ atom: IntentAtom) -> Set<String> {
    Set(normalizedTerms(atom.text))
}
