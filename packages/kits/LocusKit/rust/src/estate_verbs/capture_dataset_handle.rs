use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Create a dataset handle drawer — the only authorised path for
    /// drawers with `content_kind() == ContentKind::Dataset`.
    ///
    /// ## Why a dedicated creation seam
    ///
    /// The FDC classifier (`run_n_fdc`) is explicitly barred from emitting
    /// `ContentKind::Dataset` and skips dataset-kind drawers. The ordinary
    /// `capture(frame, now)` path validates `embedding_model_id` is non-empty
    /// and `content` is non-empty — dataset handles need both a sentinel
    /// model ID and structured JSON content, which `capture` does not produce.
    ///
    /// ## Sensitivity floor invariant
    ///
    /// Rows appended to the backing table are expected to carry sensitivity
    /// at or below `sensitivity_raw`. Nothing enforces this floor.
    ///
    /// ## Parameters
    ///
    /// - `dataset_id`: UUID of the already-created dataset in the DatasetStore.
    /// - `columns`: Column schema summary at creation time.
    /// - `row_count`: Row count at creation time. Informational; may drift.
    /// - `source_description`: Human-readable provenance.
    /// - `wing`: Wing name. `None` resolves to the estate's default wing.
    /// - `room`: Room name. Must be non-empty.
    /// - `added_by`: Actor identifier. Must be non-empty.
    /// - `sensitivity_raw`: `AdjectiveSensitivity` raw value (0/16/32/48).
    /// - `udc_code`: UDC classification code. Must be non-empty (I-5).
    /// - `now`: Epoch millisecond timestamp from the caller.
    #[allow(clippy::too_many_arguments)]
    pub fn capture_dataset_handle(
        &self,
        dataset_id: uuid::Uuid,
        columns: Vec<crate::dataset_handle::DatasetColumnSummary>,
        row_count: i64,
        source_description: &str,
        wing: Option<&str>,
        room: &str,
        added_by: &str,
        sensitivity_raw: i64,
        udc_code: &str,
        now: i64,
    ) -> Result<crate::drawer::Drawer, LocusKitError> {
        // bit_field is re-exported from substrate_kernel; bitmap_ops only
        // shadows it locally and the re-export is private.
        use substrate_kernel::bit_field;
        use crate::dataset_handle::{DatasetHandleContent, DATASET_HANDLE_EMBEDDING_MODEL_ID};
        use crate::default_wings::DEFAULT_WING_NAME;
        use crate::drawer::Drawer;
        use crate::drawer_operational::{CaptureChannel, ContentKind};
        use crate::provenance::SourceType;
        use uuid::Uuid;

        if room.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "captureDatasetHandle: room must not be empty".to_string(),
            ));
        }
        if added_by.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "captureDatasetHandle: added_by must not be empty".to_string(),
            ));
        }
        if udc_code.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "captureDatasetHandle: udc_code must not be empty (spec I-5)".to_string(),
            ));
        }

        // Encode handle payload as JSON for Drawer.content.
        let handle_content = DatasetHandleContent {
            dataset_id,
            columns,
            row_count,
            source_description: source_description.to_string(),
            table_signature: None,
            column_signatures: None,
        };
        let content_json = handle_content
            .encode()
            .map_err(LocusKitError::InvalidContent)?;

        // Operational bitmap (cookbook §2.4 v0.6):
        //   bits 0–5   capture_channel — Typed (raw 0)
        //   bits 6–11  content_kind    — Dataset (raw 7)
        //   bits 12–23 feature_flags   — none set
        let op_bitmap = bit_field::write_field(
            ContentKind::Dataset.raw_value(),
            bit_field::write_field(CaptureChannel::Typed.raw_value(), 0, 0, 6),
            6,
            6,
        );

        // Adjective bitmap (cookbook §2.3 v0.6):
        //   bits 0–5   state       — Active (raw 0)
        //   bits 6–11  sensitivity — caller-supplied scale-gapped raw
        //   bits 12–17 exportability — Private (raw 0)
        //   bits 18–23 trust       — Verbatim (raw 0)
        let adj_bitmap = bit_field::write_field(sensitivity_raw, 0, 6, 6);

        // Provenance bitmap (cookbook §2.5):
        //   bits 0–5   source_type — User (raw 0)
        //   all other fields default to 0
        let provenance_bitmap = bit_field::write_field(SourceType::User.raw_value(), 0, 0, 6);

        // Resolve wing/room to node IDs via NodeStore.
        let wing_name = wing
            .map(|s| s.to_string())
            .unwrap_or_else(|| DEFAULT_WING_NAME.to_string());
        let node_store = self.node_store.as_ref().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "captureDatasetHandle: NodeStore not available — estate not fully initialized"
                    .to_string(),
            )
        })?;
        let root = node_store.root_node()?.ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "captureDatasetHandle: estate root node not found — estate not provisioned"
                    .to_string(),
            )
        })?;
        let wing_node = node_store.create_node(&wing_name, root.id, now)?;
        let room_node = node_store.create_node(room, wing_node.id, now)?;

        let drawer_id = crate::drawer_id_mint::mint_drawer_id();
        let mut drawer = Drawer::new(
            drawer_id,
            content_json,
            room_node.id.to_string(),
            added_by.to_string(),
            now,
            DATASET_HANDLE_EMBEDDING_MODEL_ID.to_string(),
        );
        drawer.adjective_bitmap = adj_bitmap;
        drawer.operational_bitmap = op_bitmap;
        drawer.provenance = provenance_bitmap;
        drawer.lineage_id = Uuid::new_v4();
        drawer.udc_code = udc_code.to_string();
        drawer.event_time = now;

        self.store.add_drawer(&drawer, now)?;
        Ok(drawer)
    }
}
