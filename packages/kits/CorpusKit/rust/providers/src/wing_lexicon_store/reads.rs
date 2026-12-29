//! `WingLexiconStore`'s reads: `is_current`, `neighbours` and `owed_wings`.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::checkpoint::decode_checkpoint;
use super::support::{storage_error, TABLE, VERSION};
use super::{WingLexiconError, WingLexiconNeighbour, WingLexiconRead, WingLexiconStore};

impl WingLexiconStore {
    pub fn is_current(&self, wing_id: &str, membership_revision: &str) -> Result<bool, WingLexiconError> {
        let (state, _) = self.current(&Self::model_id(wing_id)?)?;
        Ok(!state.dirty && state.generation.is_some() && state.membership_revision == membership_revision)
    }
    pub fn neighbours(&self, wing_id: &str, term: &str, limit: usize) -> Result<WingLexiconRead, WingLexiconError> {
        if !(1..=32).contains(&limit) { return Err(WingLexiconError::WorkLimit); }
        let model_id = Self::model_id(wing_id)?;
        let (state, _) = self.current(&model_id)?;
        if state.dirty { return Err(WingLexiconError::Dirty); }
        let generation = state.generation.ok_or(WingLexiconError::Unavailable)?;
        self.open_payload_declaration()?;
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new(TABLE, "model_id"), TypedValue::Text(model_id)),
            StoragePredicate::Eq(Column::new(TABLE, "generation"), TypedValue::Text(generation.clone())),
            StoragePredicate::Eq(Column::new(TABLE, "term"), TypedValue::Text(term.into()))]);
        let rows = self.storage.row_store().query(TABLE, Some(&predicate), &[], Some(1), None).map_err(storage_error)?;
        let bytes = match rows.first().and_then(|r| r.get("payload")) { Some(TypedValue::Blob(bytes)) => bytes.as_slice(), _ => &[] };
        let mut neighbours = vec![];
        if !bytes.is_empty() {
            if bytes.len() < 5 || &bytes[0..4] != b"WLX1" || bytes[4] > 32 { return Err(WingLexiconError::CorruptPayload); }
            let mut offset = 5usize;
            for _ in 0..bytes[4] {
                if offset + 2 > bytes.len() { return Err(WingLexiconError::CorruptPayload); }
                let len = u16::from_be_bytes([bytes[offset],bytes[offset+1]]) as usize; offset += 2;
                if offset + len + 2 > bytes.len() { return Err(WingLexiconError::CorruptPayload); }
                let term_id = std::str::from_utf8(&bytes[offset..offset+len]).map_err(|_| WingLexiconError::CorruptPayload)?.to_string(); offset += len;
                let score = u16::from_be_bytes([bytes[offset],bytes[offset+1]]); offset += 2;
                if score > i16::MAX as u16 { return Err(WingLexiconError::CorruptPayload); }
                neighbours.push(WingLexiconNeighbour { term_id, encoded_score: score as i16 });
            }
            if offset != bytes.len() { return Err(WingLexiconError::CorruptPayload); }
        }
        neighbours.truncate(limit);
        Ok(WingLexiconRead { wing_id: wing_id.into(), generation, term: term.into(), neighbours })
    }
    pub fn owed_wings(&self) -> Result<Vec<String>, WingLexiconError> {
        let rows = self.storage.row_store().query("corpus_provider_counts", None, &[], None, None)
            .map_err(storage_error)?;
        let mut owed = Vec::new();
        for row in rows {
            let (Some(TypedValue::Text(model)), Some(TypedValue::Text(version)),
                 Some(TypedValue::Blob(bytes))) = (row.get("model_id"), row.get("model_version"), row.get("counts")) else { continue; };
            if !model.starts_with("ppmi-v1/") || version != VERSION { continue; }
            let state = decode_checkpoint(bytes).map_err(|_| WingLexiconError::CorruptPayload)?;
            if state.dirty || state.generation.is_none() { owed.push(model["ppmi-v1/".len()..].to_string()); }
        }
        owed.sort();
        Ok(owed)
    }
}
