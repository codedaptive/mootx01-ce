use persistence_kit::*;
use uuid::Uuid;
use std::collections::BTreeMap;
use persistence_kit::schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration};
use crate::common::{ScratchDir, Scratched};

mod ladders;
mod migrate_drop;

mod support;
