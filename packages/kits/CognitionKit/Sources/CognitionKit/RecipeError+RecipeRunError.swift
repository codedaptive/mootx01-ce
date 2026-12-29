// MARK: - Conversion helpers

import Foundation

extension RecipeError {
    /// Lift this `RecipeError` into a `RecipeRunError`. Convenience for
    /// call sites that throw through the `RecipeRunError` surface.
    public var asRunError: RecipeRunError { .recipe(self) }
}
