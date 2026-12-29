//! `ResidentArrayStore`: reading and parsing a sidecar.

use super::*;

impl ResidentArrayStore {
    /// Read and parse a `.vec` sidecar file.
    ///
    /// The file is read whole with `fs::read` into a heap buffer.
    pub fn read_sidecar(
        path: &Path,
    ) -> Result<(ResidentVectorArray, GenerationStamp), SynapseKitError> {
        Self::discard_stale_temp(path);
        let data = fs::read(path).map_err(|e| {
            SynapseKitError::StoreUnavailable(format!(
                "ResidentArrayStore.read_sidecar: could not read {:?}: {}", path, e
            ))
        })?;
        Self::parse_sidecar(&data)
    }

    /// Parse raw `.vec` bytes into a `ResidentVectorArray` and the
    /// serving-generation stamp it was built under.
    ///
    /// `pub` so tests can exercise the codec directly without touching the
    /// filesystem.
    pub fn parse_sidecar(
        data: &[u8],
    ) -> Result<(ResidentVectorArray, GenerationStamp), SynapseKitError> {
        // Magic (bytes 0..4)
        if data.len() < 4 {
            return Err(SynapseKitError::DecodingFailure(
                "ResidentArrayStore: sidecar too short for magic".into(),
            ));
        }
        if data[0..4] != VEC_MAGIC {
            return Err(SynapseKitError::DecodingFailure(format!(
                "ResidentArrayStore: bad magic {:?}; expected {:?}",
                &data[0..4], VEC_MAGIC
            )));
        }
        let mut pos = 4; // start parsing after the 4-byte magic

        // Version
        let version = read_le_u16(data, pos)?; pos += 2;
        if version != VEC_VERSION {
            return Err(SynapseKitError::DecodingFailure(format!(
                "ResidentArrayStore: unsupported version {version}; expected {VEC_VERSION}"
            )));
        }

        // Kind
        check_bounds(data, pos, 1, "kind")?;
        let kind_raw = data[pos]; pos += 1;
        let kind = match kind_raw {
            0 => VectorKind::Binary,
            1 => VectorKind::Float32,
            2 => VectorKind::Int8,
            _ => return Err(SynapseKitError::DecodingFailure(
                format!("ResidentArrayStore: unknown kind byte {kind_raw}")
            )),
        };

        // Stride + Count + LiveCount
        let stride = read_le_u32(data, pos)? as usize; pos += 4;
        let count  = read_le_u32(data, pos)? as usize; pos += 4;
        // live_count: read and discard — recomputed from the tombstone
        // bitmap after load; the parsed value is cross-checked in tests.
        let _live_count = read_le_u32(data, pos)? as usize; pos += 4;

        // Serving-generation stamp.
        let generation_count = read_le_u32(data, pos)? as usize; pos += 4;
        let mut generations = GenerationStamp::new();
        for _ in 0..generation_count {
            let model_id = read_utf8_string(data, pos)?;
            pos += 4 + model_id.len();
            check_bounds(data, pos, 8, "serving_generation")?;
            let serving = read_le_i64(data, pos)?; pos += 8;
            generations.insert(model_id, serving);
        }

        // Tombstones
        let tombstone_words = read_le_u32(data, pos)? as usize; pos += 4;
        // Guard against overflow in tombstone_words * 8: a malformed sidecar
        // can carry a tombstone_words value large enough that the multiplication
        // overflows usize, producing a spuriously small bound (debug: panic,
        // release: wraps). Use checked_mul so both modes fail closed with an error.
        let tombstone_block = tombstone_words.checked_mul(8).ok_or_else(|| {
            SynapseKitError::DecodingFailure(
                "ResidentArrayStore: tombstone block size overflows usize".into(),
            )
        })?;
        check_bounds(data, pos, tombstone_block, "tombstone block")?;
        let mut tombstones = Vec::with_capacity(tombstone_words);
        for _ in 0..tombstone_words {
            tombstones.push(read_le_u64(data, pos)?);
            pos += 8;
        }

        // Vectors block
        // Guard against overflow in count * stride: a malformed sidecar can carry
        // values large enough that their product overflows usize. checked_mul
        // fails closed with an error in both debug and release builds.
        let vectors_bytes = count.checked_mul(stride).ok_or_else(|| {
            SynapseKitError::DecodingFailure(
                "ResidentArrayStore: vectors block size overflows usize".into(),
            )
        })?;
        check_bounds(data, pos, vectors_bytes, "vectors block")?;
        let storage = data[pos..pos + vectors_bytes].to_vec();
        pos += vectors_bytes;

        // Keys block
        let mut keys = Vec::with_capacity(count);
        for _ in 0..count {
            let (key, consumed) = decode_key(data, pos)?;
            keys.push(key);
            pos += consumed;
        }

        // Partition index. The run table is derivable from the keys, and a scan
        // trusts it to name each model's slots: a table that is not the keys'
        // own is a corrupt or foreign sidecar, rejected like a bad magic so the
        // store rebuilds from the table rather than scanning the wrong slots.
        let (partitions, consumed) = decode_partitions(data, pos)?;
        pos += consumed;
        let _ = pos; // silence unused warning
        if partitions != ResidentVectorArray::build_partitions(&keys) {
            return Err(SynapseKitError::DecodingFailure(
                "ResidentArrayStore: partition index is not the model run table of the keys".into(),
            ));
        }

        Ok((
            ResidentVectorArray {
                kind, stride, count, storage, keys,
                model_partitions: partitions,
                tombstones,
            },
            generations,
        ))
    }
}
