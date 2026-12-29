pub const RESET_ESTATE: &str = "DO $$ DECLARE s text; BEGIN \
    FOR s IN SELECT nspname FROM pg_namespace \
    WHERE nspname !~ '^pg_' AND nspname NOT IN ('public', 'information_schema') \
    LOOP EXECUTE format('DROP SCHEMA %I CASCADE', s); END LOOP; END $$";
