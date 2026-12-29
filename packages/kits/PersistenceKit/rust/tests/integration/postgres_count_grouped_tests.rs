// codechi:test zit
use crate::common::TestDatabase;
use crate::conformance::{count_grouped_fixtures, Factory};
use crate::postgres_reset_estate::RESET_ESTATE;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use uuid::Uuid;

#[test]
fn postgres_count_grouped() {
    let Some(database) = TestDatabase::from_env("postgres_count_grouped") else { return };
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
    count_grouped_fixtures("PostgreSQL", &factory);
}
