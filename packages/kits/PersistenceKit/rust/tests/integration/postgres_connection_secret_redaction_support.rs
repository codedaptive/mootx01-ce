use crate::common::TestDatabase;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use uuid::Uuid;

pub(super) fn storage(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage")
}

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("ConnectionStringKit", 1, vec![])
}

pub(super) fn check_server_error(branch: &str) {
    let Some(db) = TestDatabase::from_env("open_error_carries_no_connection_secret") else {
        return;
    };
    let role = format!("moot-pw-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let mut admin = postgres::Client::connect(db.url(), postgres::NoTls).expect("admin client");
    admin
        .batch_execute(&format!("CREATE ROLE \"{role}\" LOGIN PASSWORD 'p@ss:w/rd';"))
        .expect("create the role");

    let (scheme, rest) = db.url().split_once("://").expect("URL form");
    let (_, host_and_rest) = rest.split_once('@').expect("userinfo in the base URL");
    let (host, path_and_query) = host_and_rest.split_once('/').expect("database path in the base URL");
    let query = path_and_query.split_once('?').map(|(_, q)| format!("?{q}")).unwrap_or_default();
    let url = format!(
        "{scheme}://{}:p%40ss%3Aw%2Frd@{host}/p%40ss%3Aw%2Frd{query}",
        role.replace('-', "%2D")
    );

    let s = storage(&url);
    let opened = s.open(&schema());
    let _ = s.close();
    admin.batch_execute(&format!("DROP ROLE \"{role}\";")).expect("drop the role");
    let err = opened.expect_err("open must fail: the database does not exist");
    for text in [format!("{err}"), format!("{err:?}")] {
        assert!(!text.contains("p@ss:w/rd"), "open error text carries the decoded password");
        assert!(!text.contains("p%40ss%3Aw%2Frd"), "open error text carries the encoded password");
        assert!(!text.contains(&url), "open error text carries the URL");
        assert!(text.contains("[REDACTED]"), "open error text does not carry [REDACTED]");
        assert!(text.contains("does not exist"), "open error text does not carry the server's reason");
        assert!(
            text.contains("[REDACTED]\" does not exist") || text.contains("[REDACTED]\\\" does not exist"),
            "open error text does not carry the redacted database name and server's reason"
        );
        assert!(text.contains(branch), "wrong connection branch: {text}");
        if branch == "postgres connect: " {
            assert!(!text.contains("(TLS)"), "plaintext error names TLS: {text}");
        }
    }
}
