use corpus_kit::CorpusContentSource;
use genius_locus_kit::intake::LocusDrawerContentSource;

/// FNV-1a fold over the exact ordered token stream consumed by the trainers.
/// Length prefixes make concatenation unambiguous and keep this diagnostic
/// independent of provider basis math.
pub(super) fn token_stream_fingerprint(source: &LocusDrawerContentSource) -> Result<(String, usize), String> {
    fn fold(hash: &mut u64, bytes: &[u8]) {
        for byte in bytes {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    fn fold_length(hash: &mut u64, value: usize) {
        fold(hash, &(value as u64).to_le_bytes());
    }

    let mut hash = 0xcbf29ce484222325u64;
    let mut token_count = 0usize;
    let mut ids = source
        .active_content_ids()
        .map_err(|error| format!("{error:?}"))?;
    ids.sort();
    for id in ids {
        fold_length(&mut hash, id.len());
        fold(&mut hash, id.as_bytes());
        let Some(record) = source.record(&id).map_err(|error| format!("{error:?}"))? else {
            fold_length(&mut hash, 0);
            continue;
        };
        let tokens = corpus_kit::default_keyword_tokens(&record.text);
        fold_length(&mut hash, tokens.len());
        token_count += tokens.len();
        for token in tokens {
            fold_length(&mut hash, token.len());
            fold(&mut hash, token.as_bytes());
        }
    }
    Ok((format!("{hash:016x}"), token_count))
}
