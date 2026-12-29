//! `imported_plan`: the plan token of an import plan over a one-record seed.

use serde_json::json;

use super::record::record;
use super::scratch::Scratch;
use super::token::token;
use crate::community::transfer::CommunityTransferCoordinator;

pub fn imported_plan(s: &Scratch, c: &CommunityTransferCoordinator) -> String {
    token(&c.import_plan(&s.seed(json!([record("one")]))))
}
