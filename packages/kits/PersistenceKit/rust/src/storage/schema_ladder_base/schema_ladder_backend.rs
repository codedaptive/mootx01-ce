use crate::storage::schema_ladder_backend::SchemaLadderBackend;
use crate::storage::SchemaLadderBase;

#[doc(hidden)]
pub fn schema_ladder_backend<'a>(base: &SchemaLadderBase<'a>) -> SchemaLadderBackend<'a> {
    base.backend
}
