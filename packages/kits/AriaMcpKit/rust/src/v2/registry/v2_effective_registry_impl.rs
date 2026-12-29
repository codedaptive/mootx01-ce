//! Building `V2EffectiveRegistry` from a catalog input, and its reads.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::v2::operation::{V2AvailabilityInputs, V2DirectoryRecord, V2OperationDescriptor};

use super::{V2CapabilityDigestInput, V2CatalogInput, V2EffectiveRegistry, V2RegistryError};

impl V2EffectiveRegistry {
    pub fn build(
        input: V2CatalogInput,
        inputs: V2AvailabilityInputs,
    ) -> Result<Self, V2RegistryError> {
        let mut identities = BTreeSet::new();
        let mut operations = BTreeMap::new();
        for operation in input.operations {
            if !identities.insert(operation.identity.clone()) {
                return Err(V2RegistryError::DuplicateIdentity(operation.identity));
            }
            if !operation.availability.is_satisfied_by(&inputs) {
                continue;
            }
            if operations
                .insert(operation.public_name.clone(), operation.clone())
                .is_some()
            {
                return Err(V2RegistryError::DuplicatePublicName(operation.public_name));
            }
        }

        let mut directory_records = BTreeMap::new();
        for record in input.directory_records {
            if !record.availability.is_satisfied_by(&inputs) {
                continue;
            }
            if directory_records
                .insert(record.recipe_id.clone(), record.clone())
                .is_some()
            {
                return Err(V2RegistryError::DuplicateDirectoryRecord(record.recipe_id));
            }
        }

        Ok(Self {
            inputs,
            operations,
            directory_records,
        })
    }

    pub fn inputs(&self) -> &V2AvailabilityInputs {
        &self.inputs
    }

    /// Effective callable records only: directory records never enter tools/list.
    pub fn operations(&self) -> impl Iterator<Item = &V2OperationDescriptor> {
        self.operations.values()
    }

    pub fn operation(&self, public_name: &str) -> Option<&V2OperationDescriptor> {
        self.operations.get(public_name)
    }

    pub fn directory_records(&self) -> impl Iterator<Item = &V2DirectoryRecord> {
        self.directory_records.values()
    }

    pub fn digest_input(&self) -> V2CapabilityDigestInput {
        let operations = self
            .operations()
            .map(|operation| {
                json!({
                    "identity": operation.identity,
                    "public_name": operation.public_name,
                    "effect": operation.effect,
                    "input_schema": operation.input_schema,
                    "output_schema": operation.projection.output_schema,
                    "recipe_bindings": operation.recipe_bindings,
                })
            })
            .collect();
        V2CapabilityDigestInput {
            build_id: self.inputs.build_id.clone(),
            visible_features: self.inputs.enabled_features.clone(),
            visible_lanes: self.inputs.visible_lanes.clone(),
            operations,
        }
    }
}
