pub(crate) mod schema_ladder_backend;

use super::schema_ladder_backend::SchemaLadderBackend;

pub struct SchemaLadderBase<'a> {
    pub(crate) backend: SchemaLadderBackend<'a>,
}
