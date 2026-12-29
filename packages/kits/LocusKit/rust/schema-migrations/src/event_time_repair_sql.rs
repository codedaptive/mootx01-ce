pub const EVENT_TIME_REPAIR_SQL: &str =
    "UPDATE \"drawers\" SET \"eventTime\" = \"filedAt\" WHERE \"eventTime\" IS NULL";
