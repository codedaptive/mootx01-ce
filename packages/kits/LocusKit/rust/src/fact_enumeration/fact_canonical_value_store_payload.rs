use super::*;

impl FactCanonicalValueStore {
    /// The `canonical_payload` bytes of `value`. Object keys are sorted and
    /// slashes are not escaped, so the bytes match the Swift wire format. The
    /// shared vector `Tests/Conformance/canonical_payload_v1.json` pins them.
    /// Fails only for a template payload confidence outside [0, 1], which the
    /// decoder in both ports refuses.
    pub fn encoded_payload(value: &KGFactCanonicalValue) -> Result<Vec<u8>, LocusKitError> {
        let refused = || LocusKitError::InvalidContent("canonical fact JSON encoding failed".into());
        // A confidence outside [0, 1] is refused, non-finite values included
        // (`to_value` would turn those into `null`). The decoder would never
        // read the row back.
        if !confidences_in_range(value) { return Err(refused()); }
        let tree = serde_json::to_value(value).map_err(|_| refused())?;
        crate::canonical_payload_json::swift_json_bytes(&tree).ok_or_else(refused)
    }

    /// The deepest nesting a canonical payload may have. A value nests three
    /// levels; bytes nested deeper are not a canonical value in either port.
    pub const MAXIMUM_PAYLOAD_NESTING: usize = 8;

    /// Decodes stored `canonical_payload` bytes in the shared format, or
    /// `None` when they are not a canonical value: undecodable, nested deeper
    /// than `MAXIMUM_PAYLOAD_NESTING` or otherwise outside the shape both
    /// ports decode identically (`shared_shape`), carrying U+0000 in an
    /// identity field (the fields `values` cross-checks against the row's
    /// columns), or carrying a template payload confidence or finder
    /// confidence outside [0, 1] (`confidences_in_range`). The shared vector's
    /// `rejected` and `accepted` tables pin the decoding in both ports.
    pub fn decode_payload(bytes: &[u8]) -> Option<KGFactCanonicalValue> {
        shared_shape(bytes)?;
        let value = serde_json::from_slice::<KGFactCanonicalValue>(bytes).ok()?;
        let identity = [&value.catalog_id, &value.catalog_digest, &value.shape_id, &value.predicate_id, &value.normalized_value];
        (identity.iter().all(|field| !field.contains('\0')) && confidences_in_range(&value)).then_some(value)
    }

    /// The shared-format value of bytes in the earlier Rust encoding
    /// (snake_case keys, the assertion kind as a name, absent optionals as
    /// `null`), or `None` when the bytes are not in that encoding or `mootx01
    /// upgrade` cannot convert them (an unknown assertion name or vocabulary
    /// value, or an identity `insert` refuses). Readers use it only to decide
    /// that a row needs the upgrade; the upgrade's convergence uses it to
    /// rewrite the row, so the two agree on every row.
    pub fn earlier_rust_payload_value(bytes: &[u8]) -> Option<KGFactCanonicalValue> {
        shared_shape(bytes)?;
        let old = serde_json::from_slice::<EarlierRustCanonicalValue>(bytes).ok()?;
        let assertion_kind = match old.assertion_kind.as_str() {
            "asserted" => KGAssertionKind::Asserted,
            "inferred" => KGAssertionKind::Inferred,
            "hypothesized" => KGAssertionKind::Hypothesized,
            "contradicted" => KGAssertionKind::Contradicted,
            _ => return None,
        };
        if old.payload_version <= 0 || old.catalog_id.is_empty() || old.shape_id.is_empty() || old.predicate_id.is_empty() {
            return None;
        }
        let value = KGFactCanonicalValue {
            template_payload: old.template_payload, source_attribution_proof: old.source_attribution_proof,
            catalog_id: old.catalog_id, catalog_digest: old.catalog_digest, shape_id: old.shape_id,
            predicate_id: old.predicate_id, value_type: old.value_type, normalized_value: old.normalized_value,
            temporal_precision: old.temporal_precision, assertion_kind, polarity: old.polarity,
            modality: old.modality, attribution: old.attribution, payload_version: old.payload_version,
        };
        // The converted value must be one the shared decoder accepts.
        Self::decode_payload(&Self::encoded_payload(&value).ok()?)
    }
}

/// Whether the template payload's confidences, where present, lie in [0, 1].
/// Writers produce only such values (contract 2.0.0 C16 and C17). A stored row
/// outside the range, which a tampered or synced row could carry into the
/// quality rank, is not a canonical value.
fn confidences_in_range(value: &KGFactCanonicalValue) -> bool {
    value.template_payload.as_ref().is_none_or(|payload| {
        [payload.confidence, payload.finder_confidence].iter().flatten().all(|c| (0.0..=1.0).contains(c))
    })
}

/// The shape both ports decode identically, or `None` when the bytes fall
/// outside it. Swift: `FactCanonicalValueStore.hasSharedShape`, the same recogniser.
/// It accepts RFC 8259 JSON (Foundation's decoder accepts more: trailing commas, and
/// any text in a value it never reads), subject to these rules:
/// - the bytes are valid UTF-8 and the top-level value is an object;
/// - whitespace is space, tab, LF or CR only;
/// - no `\u` escape is a lone surrogate, refused wherever it appears so that
///   the two decoders agree;
/// - object keys, after unescaping, are ASCII and appear once per object.
///   With ASCII keys, Unicode-equivalence and byte comparison agree, and
///   template field names are ASCII by the template library's rule;
/// - nesting is no deeper than `MAXIMUM_PAYLOAD_NESTING`;
/// - an `INTEGER_KEYS` value that is a number is a plain integer literal that
///   fits in Int64;
/// - every number token is at most `MAXIMUM_NUMBER_BYTES` long, has a
///   magnitude of at most `MAXIMUM_NUMBER_MAGNITUDE`, does not round to zero
///   from a non-zero literal, and is not a zero written with an exponent or a
///   minus sign (the two decoders treat each of those differently).
///
/// Doubles are read correctly rounded: every workspace member builds
/// serde_json with `float_roundtrip` (root `Cargo.toml`). The shared vector
/// `Tests/Conformance/json_float_parse_v1.json` pins that in both ports.
fn shared_shape(bytes: &[u8]) -> Option<()> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut parser = Recogniser { bytes, text, index: 0 };
    parser.whitespace();
    if parser.peek() != Some(b'{') { return None; }
    parser.value(1, None)?;
    parser.whitespace();
    (parser.index == bytes.len()).then_some(())
}

/// The earlier Rust encoding of `KGFactCanonicalValue`, read only through
/// `FactCanonicalValueStore::earlier_rust_payload_value`. Unknown keys are
/// ignored, as the shared decoder ignores them.
#[derive(serde::Deserialize)]
struct EarlierRustCanonicalValue {
    #[serde(default)]
    template_payload: Option<crate::fact_query::KGFactTemplatePayload>,
    #[serde(default, rename = "sourceAttributionProof")]
    source_attribution_proof: Option<serde_json::Value>,
    catalog_id: String,
    catalog_digest: String,
    shape_id: String,
    predicate_id: String,
    value_type: String,
    normalized_value: String,
    #[serde(default)]
    temporal_precision: Option<String>,
    assertion_kind: String,
    polarity: String,
    modality: String,
    #[serde(default)]
    attribution: Option<String>,
    #[serde(deserialize_with = "crate::fact_query::swift_int")]
    payload_version: i64,
}
