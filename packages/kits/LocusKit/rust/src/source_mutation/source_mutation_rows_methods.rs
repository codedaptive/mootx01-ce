use super::source_mutation_rows::SourceMutationRows;
use persistence_kit::error::StorageResult;
use persistence_kit::{Column, StoragePredicate, StorageRow, TypedValue};

impl SourceMutationRows {
    pub(super) fn row(&self, id: Option<&TypedValue>) -> StorageResult<Option<StorageRow>> {
        let Some(id) = id else { return Ok(None); };
        Ok(self.base.query("drawers", Some(&StoragePredicate::Eq(Column::new("drawers", "id"), id.clone())), &[], Some(1), None)?.into_iter().next()) // id-binding: stored-row key
    }
    pub(super) fn notify(&self, before: Option<&StorageRow>, after: Option<&StorageRow>) -> StorageResult<()> {
        let bits = |row: Option<&StorageRow>| match row.and_then(|r| r.get("adjectiveBitmap")) {
            Some(TypedValue::Int(n)) | Some(TypedValue::Bitmap(n)) => n & 0xfff, _ => 0,
        };
        if before.is_some() && after.is_some() && bits(before) == bits(after)
            && ["content", "parent_node_id", "tombstonedAt"].iter().all(|key| before.and_then(|r| r.get(*key)) == after.and_then(|r| r.get(*key))) { return Ok(()); }
        self.session.observe(before, after, &self.base, self.now)
    }
}
