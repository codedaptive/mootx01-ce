//! `exported_plan`: the plan token of an `eligible-all` export plan to
//! `out.json` in the target directory.

use super::scratch::Scratch;
use super::token::token;
use crate::community::transfer::CommunityTransferCoordinator;

pub fn exported_plan(s: &Scratch, c: &CommunityTransferCoordinator) -> String {
    token(&c.export_plan(&s.bookmark(), "out.json", "eligible-all"))
}
