//! Unit tests: timestamp clamping and skipping corrupt rows.

use super::*;
use crate::timestamp::{MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};
use crate::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    Storage, TableDeclaration, TypedValue,
};
use uuid::Uuid;

mod iso8601_clamp;
mod skip_corrupt;
mod support;

use support::*;
