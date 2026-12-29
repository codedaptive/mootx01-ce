//! Typed ARIA v2 cognition directory adapters.
//!
//! These adapters read the lower tool and CognitionKit registries directly.
//! They never call a recipe runner or interpret its rendered response.

mod cognition_catalog_failure;
mod cognition_catalog_failure_impl;
mod cognition_catalog_operation;
mod cognition_catalog_request;
mod cognition_catalog_request_impl;
mod cognition_catalog_service;
mod cognition_catalog_service_impl;
mod cognition_lenses_data;
mod cognition_recipe_descriptor;
mod cognition_recipes_data;
mod cognition_tool_descriptor;
mod list_tool_names;

pub use cognition_catalog_failure::CognitionCatalogFailure;
pub use cognition_catalog_operation::CognitionCatalogOperation;
pub use cognition_catalog_request::CognitionCatalogRequest;
pub use cognition_catalog_service::CognitionCatalogService;
pub use cognition_lenses_data::CognitionLensesData;
pub use cognition_recipe_descriptor::CognitionRecipeDescriptor;
pub use cognition_recipes_data::CognitionRecipesData;
pub use cognition_tool_descriptor::CognitionToolDescriptor;
pub use list_tool_names::{LIST_LENSES_TOOL, LIST_RECIPES_TOOL};
