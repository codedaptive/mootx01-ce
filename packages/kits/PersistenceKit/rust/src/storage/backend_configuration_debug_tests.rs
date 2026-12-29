// codechi:test zut
use crate::storage::{BackendConfiguration, EstateConfiguration};

const CONNECTION_STRING: &str = "postgres://moot_user:s3cretPW@db.example.com:5432/estate";

fn postgres_backend() -> BackendConfiguration {
    BackendConfiguration::Postgresql {
        connection_string: CONNECTION_STRING.to_owned(),
        pool_size: 4,
        connection_timeout_secs: 5.0,
        idle_timeout_secs: 300.0,
    }
}

#[test]
fn backend_configuration_debug() {
    let rows = [
        ("in memory", BackendConfiguration::InMemory, "InMemory"),
        (
            "sqlite",
            BackendConfiguration::Sqlite { path: "/tmp/estate.db".to_owned(), busy_timeout_secs: 2.5 },
            "Sqlite { path: \"/tmp/estate.db\", busy_timeout_secs: 2.5 }",
        ),
        (
            "postgresql",
            postgres_backend(),
            "Postgresql { host: \"db.example.com\", pool_size: 4, connection_timeout_secs: 5.0, idle_timeout_secs: 300.0 }",
        ),
    ];
    for (name, backend, expected) in rows {
        assert!(format!("{backend:?}") == expected, "{name}: Debug text differs from the pinned literal");
    }

    let estate = EstateConfiguration::new(uuid::Uuid::nil(), postgres_backend());
    let texts = [
        ("backend {:?}", format!("{:?}", postgres_backend())),
        ("backend {:#?}", format!("{:#?}", postgres_backend())),
        ("estate {:?}", format!("{estate:?}")),
        ("estate {:#?}", format!("{estate:#?}")),
    ];
    for (name, text) in texts {
        assert!(text.contains("db.example.com"), "{name}: the host is missing");
        assert!(!text.contains("s3cretPW"), "{name}: the password appears");
        assert!(!text.contains(CONNECTION_STRING), "{name}: the connection string appears");
    }
}
