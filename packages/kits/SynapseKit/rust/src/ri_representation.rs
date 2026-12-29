//! Explicit Random Indexing payload identities. The serving-generation writes
//! and reads on `VectorStore` are the child module `vector_store_ri`.

use crate::{SynapseKitError, VectorKind, VectorPayload};
use substrate_kernel::int8_vec;

#[path = "ri_representation/vector_store_ri.rs"]
mod vector_store_ri;

/// Baseline and two separately trained, opt-in spaces.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RIRepresentation { Fp32_2048, Int8_2048, Int8_512 }

impl RIRepresentation {
    pub fn raw_value(self) -> &'static str {
        match self { Self::Fp32_2048 => "fp32/2048", Self::Int8_2048 => "int8/2048", Self::Int8_512 => "int8/512" }
    }
    pub fn model_id(self) -> &'static str {
        match self {
            Self::Fp32_2048 => "random-indexing-v1",
            Self::Int8_2048 => "random-indexing-int8-2048-v1",
            Self::Int8_512 => "random-indexing-int8-512-v1",
        }
    }
    pub fn model_version(self) -> &'static str { "1.1.0" }
    pub fn dimensions(self) -> usize { if self == Self::Int8_512 { 512 } else { 2048 } }
    pub fn kind(self) -> VectorKind { if self == Self::Fp32_2048 { VectorKind::Float32 } else { VectorKind::Int8 } }
    pub fn for_model_id(model_id: &str) -> Option<Self> {
        [Self::Fp32_2048, Self::Int8_2048, Self::Int8_512].into_iter().find(|profile| profile.model_id() == model_id)
    }
    fn validate_vector(self, vector: &[f32]) -> Result<(), SynapseKitError> {
        if vector.len() != self.dimensions() || vector.iter().any(|v| !v.is_finite()) {
            return Err(SynapseKitError::InvalidPayload(format!("vector does not match RI profile {}", self.raw_value())));
        }
        Ok(())
    }
    pub fn encode(self, vector: &[f32]) -> Result<VectorPayload, SynapseKitError> {
        self.validate_vector(vector)?;
        if self.kind() == VectorKind::Float32 { return Ok(VectorPayload::from_f32(vector)); }
        let max = vector.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        if max > 0.0 && max / 127.0 == 0.0 {
            return Err(SynapseKitError::InvalidPayload("RI int8 scale underflow".into()));
        }
        let (quantized, scale) = int8_vec::quantize(vector);
        let payload = VectorPayload {
            kind: VectorKind::Int8, dim: self.dimensions() as u32,
            bytes: quantized.into_iter().map(|q| q as u8).collect(), scale: Some(scale),
        };
        self.validate(&payload)?;
        Ok(payload)
    }
    pub fn validate(self, payload: &VectorPayload) -> Result<(), SynapseKitError> {
        let width = if self.kind() == VectorKind::Float32 { 4 } else { 1 };
        if payload.kind != self.kind() || payload.dim as usize != self.dimensions()
            || payload.bytes.len() != self.dimensions() * width {
            return Err(SynapseKitError::InvalidPayload(format!("payload does not match RI profile {}", self.raw_value())));
        }
        if self.kind() == VectorKind::Float32 {
            if payload.scale.is_some() { return Err(SynapseKitError::InvalidPayload("FP32 RI payload carries scale".into())); }
            self.validate_vector(&payload.as_f32_vec()?)?;
        } else {
            let scale = payload.scale.ok_or_else(|| SynapseKitError::InvalidPayload("RI int8 scale missing".into()))?;
            if !scale.is_finite() || scale <= 0.0 || payload.bytes.iter().any(|b| {
                let q = *b as i8;
                q == i8::MIN || !(q as f32 * scale).is_finite()
            }) { return Err(SynapseKitError::InvalidPayload("RI int8 numeric contract violated".into())); }
        }
        Ok(())
    }
    pub fn decode(self, payload: &VectorPayload) -> Result<Vec<f32>, SynapseKitError> {
        self.validate(payload)?;
        if self.kind() == VectorKind::Float32 { return payload.as_f32_vec(); }
        Ok(int8_vec::dequantize(&payload.bytes.iter().map(|b| *b as i8).collect::<Vec<_>>(), payload.scale.unwrap()))
    }
    /// Unrelated embedding models keep the existing FP32 storage policy.
    pub fn storage_payload(floats: &[f32], model_id: &str) -> Result<VectorPayload, SynapseKitError> {
        match Self::for_model_id(model_id) {
            Some(profile) if profile != Self::Fp32_2048 => profile.encode(floats),
            _ => Ok(VectorPayload::from_f32(floats)),
        }
    }
}
