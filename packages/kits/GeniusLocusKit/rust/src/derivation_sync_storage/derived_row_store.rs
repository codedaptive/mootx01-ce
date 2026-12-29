// derivation_sync_storage/derived_row_store.rs — DerivedRowStore, the row store whose inbound deletes keep
// rows their source still permits.

use super::{source_drawers, DerivationSyncStorage, DERIVED_TABLES};
use persistence_kit::*;
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) struct DerivedRowStore { pub(super) base: Arc<dyn RowStore>, pub(super) owner: DerivationSyncStorage }
impl RowStore for DerivedRowStore {
    fn insert(&self,t:&str,v:BTreeMap<String,TypedValue>)->StorageResult<RowHandle>{self.base.insert(t,v)}
    fn upsert(&self,t:&str,v:BTreeMap<String,TypedValue>,c:&[String])->StorageResult<RowHandle>{self.base.upsert(t,v,c)}
    fn update(&self,t:&str,v:BTreeMap<String,TypedValue>,p:&StoragePredicate)->StorageResult<usize>{self.base.update(t,v,p)}
    fn delete(&self,t:&str,p:&StoragePredicate)->StorageResult<usize>{self.base.delete(t,p)}
    // Inbound rows pass through: the sensitivity ceiling below this wrapper
    // (`locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage`)
    // refuses what it may not admit, and LocusKit's inbound seam under it
    // (`locus_kit::inbound_sync::InboundSyncStorage`) recomputes their
    // device-local drawer and kg_facts bits.
    fn insert_sync(&self,t:&str,v:BTreeMap<String,TypedValue>)->StorageResult<RowHandle>{self.base.insert_sync(t,v)}
    fn upsert_sync(&self,t:&str,v:BTreeMap<String,TypedValue>,c:&[String])->StorageResult<RowHandle>{self.base.upsert_sync(t,v,c)}
    fn delete_sync(&self,t:&str,p:&StoragePredicate)->StorageResult<usize>{
        if !DERIVED_TABLES.contains(&t) && t != "drawers" { return self.base.delete_sync(t,p); }
        let rows=self.base.query(t,Some(p),&[],None,None)?;
        let key=if t=="kg_fact_canonical_values"{"fact_id"}else{"id"};
        let mut deleted=0;
        for row in rows {
            let source=self.owner.source_id(self.base.as_ref(),t,&row.values)?;
            let exists=match source { Some(id)=>!source_drawers::source_drawers(self.base.as_ref(),&id)?.is_empty(),None=>false };
            if exists && !self.owner.permits_using(self.base.as_ref(),t,&row.values)
                .map_err(|error|StorageError::BackendError { underlying: error.to_string() })? { continue }
            if let Some(id)=row.get(key) {
                deleted+=self.base.delete_sync(t,&StoragePredicate::Eq(Column::new(t,key),id.clone()))?;
            }
        }
        Ok(deleted)
    }
    fn query(&self,t:&str,p:Option<&StoragePredicate>,o:&[OrderClause],l:Option<usize>,f:Option<usize>)->StorageResult<Vec<StorageRow>>{self.base.query(t,p,o,l,f)}
    fn query_projected(&self,t:&str,c:&[&str],p:Option<&StoragePredicate>,o:&[OrderClause],l:Option<usize>,f:Option<usize>)->StorageResult<Vec<StorageRow>>{self.base.query_projected(t,c,p,o,l,f)}
    fn count(&self,t:&str,p:Option<&StoragePredicate>)->StorageResult<usize>{self.base.count(t,p)}
    fn count_grouped(&self,t:&str,g:&GroupKey,p:Option<&StoragePredicate>)->StorageResult<Vec<RowGroupCount>>{self.base.count_grouped(t,g,p)}
    // Forwarded so the base store's per-row skip runs instead of the trait
    // default, which drops the whole scan on one unreadable row.
    fn query_skip_corrupt(&self,t:&str,p:Option<&StoragePredicate>,o:&[OrderClause],l:Option<usize>,f:Option<usize>)->StorageResult<(Vec<StorageRow>,usize)>{self.base.query_skip_corrupt(t,p,o,l,f)}
    fn query_projected_skip_corrupt(&self,t:&str,c:&[&str],p:Option<&StoragePredicate>,o:&[OrderClause],l:Option<usize>,f:Option<usize>)->StorageResult<(Vec<StorageRow>,usize)>{self.base.query_projected_skip_corrupt(t,c,p,o,l,f)}
}
