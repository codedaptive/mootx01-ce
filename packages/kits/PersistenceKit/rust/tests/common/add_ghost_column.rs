pub const ADD_GHOST_COLUMN: &str = r#"ALTER TABLE "items" ADD COLUMN "ghost" TEXT; UPDATE "items" SET "ghost" = 'g'"#;
