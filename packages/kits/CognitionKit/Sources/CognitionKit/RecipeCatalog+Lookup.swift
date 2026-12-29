import Foundation

extension RecipeCatalog {
    /// The descriptor for the recipe named `name`, or nil if no shipped
    /// recipe carries that name.
    public static func descriptor(named name: String) -> RecipeDescriptor? {
        all.first { $0.name == name }
    }

    /// The names of all shipped recipes, in catalog order.
    public static var names: [String] {
        all.map(\.name)
    }
}
