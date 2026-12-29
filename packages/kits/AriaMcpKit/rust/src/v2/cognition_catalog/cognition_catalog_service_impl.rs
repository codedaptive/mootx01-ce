use std::collections::BTreeSet;

use genius_locus_kit::signal_read::SignalCapability;
use uuid::Uuid;

use super::{
    CognitionCatalogFailure, CognitionCatalogRequest, CognitionCatalogService,
    CognitionLensesData, CognitionRecipeDescriptor, CognitionRecipesData,
    CognitionToolDescriptor,
};

impl CognitionCatalogService {
    pub fn new(
        selected_estate_id: Uuid,
        callable_tool_names: BTreeSet<String>,
    ) -> Self {
        Self { selected_estate_id, callable_tool_names }
    }

    pub fn lenses(
        &self,
        request: CognitionCatalogRequest,
    ) -> Result<CognitionLensesData, CognitionCatalogFailure> {
        self.validate(request)?;
        let registry = crate::v2::catalog::selected_registry();
        let mut tools: Vec<CognitionToolDescriptor> = registry
            .operations()
            .filter(|operation| {
                operation.lens_lane_member
                    && self.callable_tool_names.contains(&operation.public_name)
            })
            .map(|operation| {
                let description = operation.help.description.clone();
                if request.verbose {
                    CognitionToolDescriptor {
                        name: operation.public_name.clone(),
                        description,
                        input_schema: Some(operation.input_schema.clone()),
                        output_schema: Some(operation.projection.output_schema.clone()),
                    }
                } else {
                    CognitionToolDescriptor {
                        name: operation.public_name.clone(),
                        description,
                        input_schema: None,
                        output_schema: None,
                    }
                }
            })
            .collect();
        // moot_list_lenses emits alphabetically by operation name. Sort
        // explicitly so the contract holds regardless of registry container
        // order.
        tools.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(CognitionLensesData { tools })
    }

    pub fn recipes(
        &self,
        request: CognitionCatalogRequest,
    ) -> Result<CognitionRecipesData, CognitionCatalogFailure> {
        self.recipes_with_signals(request, Vec::new())
    }

    pub fn recipes_with_signals(
        &self,
        request: CognitionCatalogRequest,
        signals: Vec<SignalCapability>,
    ) -> Result<CognitionRecipesData, CognitionCatalogFailure> {
        self.validate(request)?;
        let recipes = cognition_kit::recipe_catalog()
            .into_iter()
            .map(|recipe| CognitionRecipeDescriptor {
                name: recipe.name,
                version: recipe.version,
                description: recipe.description,
                // Verbose: include required_capabilities; terse: omit them.
                required_capabilities: if request.verbose {
                    Some(
                        recipe.required_capabilities
                            .into_iter()
                            .map(|capability| capability.raw_value().to_owned())
                            .collect(),
                    )
                } else {
                    None
                },
            })
            .collect();
        Ok(CognitionRecipesData { recipes, signals })
    }

    fn validate(&self, request: CognitionCatalogRequest) -> Result<(), CognitionCatalogFailure> {
        if request.estate_id.is_some_and(|estate_id| estate_id != self.selected_estate_id) {
            return Err(CognitionCatalogFailure::estate_unavailable());
        }
        Ok(())
    }
}
