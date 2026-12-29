//! `VectorPayload`: the typed vector envelope and its codecs.

use super::*;

/// Typed vector envelope. Stores raw bytes plus metadata needed to
/// decode them. The `scale` field is only meaningful for Int8 payloads
/// (applied during dequantisation: `f32_val = i8_val × scale`).
#[derive(Debug, Clone, PartialEq)]
pub struct VectorPayload {
    pub kind: VectorKind,
    /// Number of logical elements (bits for Binary, floats for Float32,
    /// quantised integers for Int8).
    pub dim: u32,
    /// Raw byte representation. Length must agree with `kind` and `dim`.
    pub bytes: Vec<u8>,
    /// Dequantisation scale for Int8; `None` for other kinds.
    pub scale: Option<f32>,
}

impl VectorPayload {
    /// Construct from a 256-bit `Engram`. The result is an exact
    /// round-trip: `from_engram(e).as_engram()` returns `e`.
    pub fn from_engram(engram: &Engram) -> Self {
        // wire_bytes() returns 4 × u64 in little-endian byte order — the
        // canonical Engram wire form.  Binary payloads ARE this wire form.
        let bytes = engram.wire_bytes().to_vec();
        VectorPayload {
            kind: VectorKind::Binary,
            dim: 256,
            bytes,
            scale: None,
        }
    }

    /// Decode a Binary payload back to an `Engram`. Fails if the kind is
    /// not Binary or the byte count is not exactly 32.
    pub fn as_engram(&self) -> Result<Engram, SynapseKitError> {
        if self.kind != VectorKind::Binary {
            return Err(SynapseKitError::InvalidPayload(format!(
                "expected Binary payload, got {:?}",
                self.kind
            )));
        }
        if self.bytes.len() != 32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "Binary payload must be 32 bytes, got {}",
                self.bytes.len()
            )));
        }
        Engram::from_wire_bytes(&self.bytes)
            .map_err(|e| SynapseKitError::DecodingFailure(format!("engram decode: {e}")))
    }

    /// Construct a Float32 payload from a slice of f32 values.
    /// Bytes are stored as `dim` × f32 LE.
    pub fn from_f32(values: &[f32]) -> Self {
        let bytes: Vec<u8> = values
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        VectorPayload {
            kind: VectorKind::Float32,
            dim: values.len() as u32,
            bytes,
            scale: None,
        }
    }

    /// Decode a Float32 payload to a `Vec<f32>`.
    pub fn as_f32_vec(&self) -> Result<Vec<f32>, SynapseKitError> {
        if self.kind != VectorKind::Float32 {
            return Err(SynapseKitError::InvalidPayload(format!(
                "expected Float32 payload, got {:?}",
                self.kind
            )));
        }
        if self.bytes.len() % 4 != 0 {
            return Err(SynapseKitError::DecodingFailure(format!(
                "Float32 payload byte count {} is not a multiple of 4",
                self.bytes.len()
            )));
        }
        Ok(self
            .bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }

    /// Refuse a payload that carries a NaN or infinite float (SYNAPSEKIT_SPEC
    /// B-13g). Every write path calls this before it touches a row.
    ///
    /// What is checked, by kind:
    /// - `Float32` and `Container`: every element. Each 4-byte little-endian
    ///   word is tested on its bit pattern: an IEEE-754 single is non-finite
    ///   exactly when its eight exponent bits (mask 0x7F80_0000) are all set,
    ///   which covers NaN and both infinities.
    /// - `Int8`: the element bytes are integers and cannot be NaN; the
    ///   dequantisation `scale` is a float and is checked, because a
    ///   non-finite scale dequantises every element to a non-finite value.
    /// - `Binary`: nothing. Its 32 bytes are Hamming bits, not floats.
    ///
    /// A `scale` on any kind is checked when present. `context` names the
    /// write in the error and is only built on refusal.
    pub(crate) fn require_finite(&self, context: impl FnOnce() -> String) -> Result<(), SynapseKitError> {
        if let Some(scale) = self.scale {
            if !scale.is_finite() {
                return Err(SynapseKitError::NonFiniteVector(format!("{}: scale is {scale}", context())));
            }
        }
        if !matches!(self.kind, VectorKind::Float32 | VectorKind::Container) {
            return Ok(());
        }
        for (index, word) in self.bytes.chunks_exact(4).enumerate() {
            let bits = u32::from_le_bytes([word[0], word[1], word[2], word[3]]);
            if bits & 0x7F80_0000 == 0x7F80_0000 {
                return Err(SynapseKitError::NonFiniteVector(format!(
                    "{}: element {index} is {}",
                    context(),
                    f32::from_bits(bits)
                )));
            }
        }
        Ok(())
    }

    /// Refuse a raw float vector handed to a write (container coefficients,
    /// an RI representation) when any element is NaN or infinite
    /// (SYNAPSEKIT_SPEC B-13g). `context` names the write in the error.
    pub(crate) fn require_finite_floats(values: &[f32], context: impl FnOnce() -> String) -> Result<(), SynapseKitError> {
        match values.iter().position(|v| !v.is_finite()) {
            Some(index) => Err(SynapseKitError::NonFiniteVector(format!(
                "{}: element {index} is {}",
                context(),
                values[index]
            ))),
            None => Ok(()),
        }
    }
}
