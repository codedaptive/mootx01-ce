// RecipeRunError.swift
//
// The typed wrapper that unifies a recipe-level guard failure (`RecipeError`)
// with a propagated substrate-operation failure (`SubstrateError`, in
// SubstrateError.swift).
//
// `Recipe.run()` is declared `async throws`. No recipe in this module
// currently throws these types. Callers can match on them.
//
// Description strings follow COGNITIONKIT_SPEC § 6.

import Foundation

// MARK: - RecipeRunError

/// The error of running a recipe: either a recipe-level `RecipeError` or a
/// propagated `SubstrateError`.
public enum RecipeRunError: Error, Sendable, Equatable, CustomStringConvertible {
    /// A recipe-level guard failure (capability gate, duplicate plan, etc.).
    case recipe(RecipeError)

    /// A propagated substrate-operation failure.
    case substrate(SubstrateError)

    /// Unwraps the `.recipe` arm if present; nil otherwise.
    public var recipeError: RecipeError? {
        if case .recipe(let e) = self { return e }
        return nil
    }

    /// Unwraps the `.substrate` arm if present; nil otherwise.
    public var substrateError: SubstrateError? {
        if case .substrate(let e) = self { return e }
        return nil
    }

    /// Delegates to the inner type's description, which carries its own
    /// identity prefix (`RecipeError.XYZ` or `SubstrateError.operation`).
    /// The case name does not appear here.
    public var description: String {
        switch self {
        case .recipe(let e): return e.description
        case .substrate(let e): return e.description
        }
    }
}
