use super::{recipe_catalog, RecipeDescriptor};

/// The descriptor named `name`, or `None`.
pub fn recipe_descriptor(name: &str) -> Option<RecipeDescriptor> {
    recipe_catalog().into_iter().find(|d| d.name == name)
}
