//! `call`: the structured result of one estate-lifecycle tool.

use crate::community::contract::CommunityDispatch;
use crate::community::review::CommunityReviewUnlock;
use locus_kit::adjectives::AdjectiveSensitivity;
use serde_json::Value;

pub fn call(d: &CommunityDispatch, tool: &str, args: Value) -> Value {
    d.dispatch(&format!("moot_community_estate_{tool}"), &args, &CommunityReviewUnlock::new(AdjectiveSensitivity::Normal, false)).unwrap()["structuredContent"].clone()
}
