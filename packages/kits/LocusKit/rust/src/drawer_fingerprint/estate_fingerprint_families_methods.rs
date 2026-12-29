use super::{capture_week_bucket, udc_prefix_hash, uuid_text, EstateFingerprintFamilies};
use crate::drawer::Drawer;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hyperplane::HyperplaneFamily;
use substrate_types::simhash;

impl EstateFingerprintFamilies {
    /// Build the four families for the named estate. `estate_uuid` is hashed
    /// verbatim. Callers holding a typed UUID pass [`uuid_text`], so both ports
    /// seed the same families.
    pub fn new(estate_uuid: impl Into<String>) -> Self {
        let estate_uuid: String = estate_uuid.into();
        let base = Self::base_seed(&estate_uuid);
        // Density 1.0 must match the other port's default. A different density would
        // silently produce incompatible fingerprints across the two ports.
        let families = HyperplaneFamily::block_families(&base, 1.0);
        EstateFingerprintFamilies {
            families,
            estate_uuid,
        }
    }

    /// Derive the 32-byte base seed from the estate UUID. The same UUID
    /// always gives the same base, and `block_families` diversifies it
    /// per block, so two replicas of an estate agree and the four
    /// families stay independent.
    pub fn base_seed(estate_uuid: &str) -> [u8; 32] {
        HyperplaneFamily::expand_seed_64(substrate_types::fnv::hash64(&format!(
            "GLfp-base:{}",
            estate_uuid
        )))
    }

    /// The estate-UUID hash byte that block 3 carries (cookbook § 3.5).
    pub fn estate_uuid_byte(&self) -> u8 {
        substrate_types::fnv::hash64(&self.estate_uuid) as u8
    }

    // MARK: - Drawer derivation

    /// Derive the structural fingerprint of a drawer.
    pub fn fingerprint(&self, drawer: &Drawer) -> Fingerprint256 {
        let bitmap_input = simhash::bitmap_input(
            drawer.adjective_bitmap as u64,
            drawer.operational_bitmap as u64,
            drawer.provenance as u64,
        );

        // qid_closure_hash: fnv::hash16 over the drawer's transitive P31/P279
        // ancestor closure (lattice_lib::qid_closure, the pinned Wikidata
        // snapshot), sorted-numeric and "|"-joined, the same substrate primitive
        // qid_direct_hash uses. The block-1 closure slot is 32 bits wide (cookbook
        // §3.3, bits 32–63); the 16-bit fold is zero-extended into it via `as u32`.
        // The Swift DrawerFingerprint uses the same closure, "|"-join, hash16 and
        // zero-extension, so both ports fill the slot identically.
        // A drawer with no QID or no ancestors → empty closure → null hash 0,
        // preserving the deterministic cross-noun null for those rows.
        let qid_closure_ancestors =
            lattice_lib::qid_closure::ancestors(drawer.wikidata_qid.as_deref().unwrap_or(""));
        let qid_closure_hash: u32 = if qid_closure_ancestors.is_empty() {
            0
        } else {
            substrate_types::fnv::hash16(&qid_closure_ancestors.join("|")) as u32
        };
        let lattice_input = simhash::lattice_input(
            udc_prefix_hash(&drawer.udc_code),
            substrate_types::fnv::hash16(drawer.wikidata_qid.as_deref().unwrap_or("")),
            qid_closure_hash,
        );

        let lineage_temporal_input = simhash::lineage_temporal_input(
            // The lineage hashes in the uppercase `uuidString` form (`uuid_text`),
            // never `to_string()`, which is lowercase.
            substrate_types::fnv::hash16(&uuid_text(&drawer.lineage_id)),
            // Fingerprint keys off event_time: bulk historical ingest must bucket to the
            // original authorship week, not the ingest instant. event_time is always
            // non-optional (resolved eagerly at construction/decode).
            capture_week_bucket(drawer.event_time),
            // Drawers carry no defer pattern; null per I-17.
            0,
            // Drawers carry no completion gradient; null per I-17.
            0,
            // Drawers carry no recency vector; null per I-17.
            0,
        );

        let channel_source_input = simhash::channel_source_input(
            drawer.channel().raw_value() as u8,
            drawer.source_type().raw_value() as u8,
            // Block 3's `capture_channel` slot per cookbook §3.5 is the OPERATIONAL
            // `CaptureChannel` axis (typed / voiced / ocr / imported / sensor / actuator),
            // distinct from the provenance `Channel` axis already supplied above.
            drawer.capture_channel().raw_value() as u8,
            drawer.sensitivity().raw_value() as u8,
            self.estate_uuid_byte(),
            // Non-AmbientSample noun; null per I-17.
            0,
        );

        simhash::fingerprint(
            &bitmap_input,
            &lattice_input,
            &lineage_temporal_input,
            &channel_source_input,
            &self.families,
        )
    }
}
