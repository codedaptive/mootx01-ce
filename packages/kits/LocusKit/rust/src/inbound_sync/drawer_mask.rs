use super::*;

pub const DRAWER_MASK: i64 = DrawerFeatureFlags::SPAN_INDEXED
    | DrawerFeatureFlags::FACTS_EXTRACTED
    | DrawerFeatureFlags::FACTS_REJECTED
    | DrawerFeatureFlags::SUBJECT_NOT_SUBJECT;
