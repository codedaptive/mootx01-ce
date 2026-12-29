//! `ResidentArrayStore`: writing the sidecar through a per-write temp file.

use super::*;

impl ResidentArrayStore {
    // ── Sidecar I/O ───────────────────────────────────────────────────────

    /// Write a `ResidentVectorArray` built under `generations` to the `.vec`
    /// format.
    ///
    /// Writes to a per-call temp (`sidecar_temp_path`), then renames it over
    /// the sidecar to avoid exposing a partially written sidecar and to keep
    /// concurrent stores from writing the same temp.
    pub fn write_sidecar(
        arr: &ResidentVectorArray,
        generations: &GenerationStamp,
        path: &Path,
    ) -> Result<(), SynapseKitError> {
        let mut buf: Vec<u8> = Vec::new();

        // Magic + version + kind + stride + count + live_count
        buf.extend_from_slice(&VEC_MAGIC);
        buf.extend_from_slice(&VEC_VERSION.to_le_bytes());
        buf.push(arr.kind as u8);
        buf.extend_from_slice(&(arr.stride as u32).to_le_bytes());
        buf.extend_from_slice(&(arr.count as u32).to_le_bytes());
        // live_count: number of non-tombstoned slots. Written for format
        // completeness; the reader discards it and stale detection counts
        // live slots from the tombstone bitmap.
        buf.extend_from_slice(&(arr.live_count() as u32).to_le_bytes());
        // Serving-generation stamp, ascending model_id: the BTreeMap
        // order, so the same registry always writes the same bytes.
        buf.extend_from_slice(&(generations.len() as u32).to_le_bytes());
        for (model_id, serving) in generations {
            let mid = model_id.as_bytes();
            buf.extend_from_slice(&(mid.len() as u32).to_le_bytes());
            buf.extend_from_slice(mid);
            buf.extend_from_slice(&serving.to_le_bytes());
        }

        // Tombstone block
        buf.extend_from_slice(&(arr.tombstones.len() as u32).to_le_bytes());
        for w in &arr.tombstones {
            buf.extend_from_slice(&w.to_le_bytes());
        }

        // Vectors block
        buf.extend_from_slice(&arr.storage);

        // Keys block
        for key in &arr.keys {
            encode_key(key, &mut buf);
        }

        // Partition index
        encode_partitions(&arr.model_partitions, &mut buf);

        // Atomic write: tmp → rename. On failure, attempt to remove this temp.
        // Later reads or missing-sidecar loads attempt cleanup of recognised
        // other-PID temps when the liveness probe returns false.
        let tmp_path = Self::sidecar_temp_path(path);
        let written = (|| -> Result<(), SynapseKitError> {
            let mut f = fs::File::create(&tmp_path).map_err(|e| {
                SynapseKitError::StoreUnavailable(format!(
                    "ResidentArrayStore.write_sidecar: could not create tmp file {:?}: {}",
                    tmp_path, e
                ))
            })?;
            f.write_all(&buf).map_err(|e| {
                SynapseKitError::StoreUnavailable(format!(
                    "ResidentArrayStore.write_sidecar: write failed: {}", e
                ))
            })?;
            f.flush().map_err(|e| {
                SynapseKitError::StoreUnavailable(format!(
                    "ResidentArrayStore.write_sidecar: flush failed: {}", e
                ))
            })?;
            drop(f);
            fs::rename(&tmp_path, path).map_err(|e| {
                SynapseKitError::StoreUnavailable(format!(
                    "ResidentArrayStore.write_sidecar: rename failed: {}", e
                ))
            })
        })();
        if written.is_err() {
            let _ = fs::remove_file(&tmp_path);
        }
        written
    }

    /// `<sidecar file name>.<pid>.<token>.<seq>.tmp` in the sidecar's
    /// directory: the temp `write_sidecar` renames over the sidecar.
    ///
    /// Two stores can share one sidecar path (two `Storage` handles on one
    /// SQLite file, or two processes), so the name is fresh on every call:
    /// `pid` tells processes apart, `token` (a v4 UUID drawn once per
    /// process) tells apart processes that reuse a pid, and `seq` tells
    /// apart calls within one process. The pid also lets cleanup ask whether
    /// the writer still runs (`should_discard_temp`).
    pub fn sidecar_temp_path(path: &Path) -> PathBuf {
        static TOKEN: OnceLock<String> = OnceLock::new();
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let token = TOKEN.get_or_init(|| uuid::Uuid::new_v4().simple().to_string());
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(
            ".{}.{}.{}.tmp",
            std::process::id(),
            token,
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        path.with_file_name(name)
    }
}
