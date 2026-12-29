// codechi:test zit
// Runs the backend-agnostic conformance suite against the PostgreSQL
// backend, but ONLY when PERSISTENCEKIT_PG_URL names a reachable server.
// Without it the test records a skip and passes (so the default crate run
// stays green without a live database), unless POSTGRES_TEST_REQUIRED is "1",
// which fails it (`common::pg_base_url`).
//
// On PostgreSQL one database is one estate: every open of a database reaches
// the same fixed `moot` schema. The suite's groups reuse kit IDs and table
// names and expect each factory() call to return an empty estate, so the run
// makes one database and each call drops non-system schemas except `public`
// (`RESET_ESTATE`) before it builds the storage, giving it an empty estate
// without creating a database per call. Every group closes its storage before
// the next call. The database is
// queued for background cleanup when the test ends. The role in the URL needs
// CREATEDB.

use crate::common;
use crate::conformance;

use crate::postgres_reset_estate::RESET_ESTATE;
use common::TestDatabase;
use conformance::{run_all, vector_fixtures, Factory};
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use uuid::Uuid;

// slow: 19 factory calls, each a schema reset and the open of an empty estate, then the group's own round
// trips, the vector group's 1,001 single-row inserts among them.
#[test]
fn postgres_conformance() {
    let Some(database) = TestDatabase::from_env("postgres_conformance") else { return };
    let url = database.url().to_string();
    let factory: Factory = Box::new(move || {
        postgres::Client::connect(&url, postgres::NoTls)
            .and_then(|mut admin| admin.batch_execute(RESET_ESTATE))
            .expect("reset the estate");
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: url.clone(),
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        );
        Box::new(PostgresStorage::new(config).expect("connect postgres")) as Box<dyn Storage>
    });
    run_all("PostgreSQL", &factory);
    vector_fixtures("PostgreSQL", &factory);
}
