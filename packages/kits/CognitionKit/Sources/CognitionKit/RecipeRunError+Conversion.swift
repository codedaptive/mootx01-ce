// MARK: - Conversion helpers

import Foundation

extension RecipeRunError {
    /// Wrap a `RecipeError` in the `.recipe` arm.
    public init(_ e: RecipeError) {
        self = .recipe(e)
    }

    /// Wrap a `SubstrateError` in the `.substrate` arm.
    public init(_ e: SubstrateError) {
        self = .substrate(e)
    }
}
