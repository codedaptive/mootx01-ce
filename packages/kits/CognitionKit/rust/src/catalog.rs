//! The recipe catalog: an enumerable registry of the behaviour recipes
//! CognitionKit ships, each with its metadata (name, version, description,
//! required capabilities). The descriptor strings are an exact contract: the
//! `moot_list_recipes` MCP tool and agent enumerators read these values
//! verbatim.

mod recipe_catalog;
mod recipe_descriptor;
mod recipe_descriptor_type;
mod recipe_names;

pub use recipe_catalog::recipe_catalog;
pub use recipe_descriptor::recipe_descriptor;
pub use recipe_descriptor_type::RecipeDescriptor;
pub use recipe_names::recipe_names;

#[cfg(test)]
mod tests;
