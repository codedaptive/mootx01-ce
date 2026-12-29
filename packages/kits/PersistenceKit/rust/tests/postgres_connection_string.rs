// codechi:test zit
//! How the PostgreSQL backend treats the credentials in a `postgres://` URL.
//!
//! - A URL the parser refuses raises `StorageError::InvalidConfiguration`
//!   whose reason, `invalid connection string: <reason>`, names the problem
//!   and never the input (SPEC I-9a): the URL carries the password, and the
//!   error text reaches logs. The refused vectors are the same three in both
//!   ports. No server is needed; the parse fails before any connection is
//!   attempted.
//! - User name and password are percent-decoded before they reach the
//!   server, so a password holding `@`, `:` or `/` (which must be
//!   percent-encoded in the URL) authenticates. Live: gated on
//!   PERSISTENCEKIT_PG_URL; the cluster `make pg-up` starts uses
//!   scram-sha-256, so a wrong password is refused.

use crate::common;

use common::TestDatabase;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, PostgresStorage, Storage, StorageError,
};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The password every refused vector carries; it must not appear in the error.
const REFUSED_PASSWORD: &str = "s3cretPW";

/// URLs the parser refuses: a port that is not a number, a scheme that is
/// not postgres, and an unclosed IPv6 bracket. Each carries REFUSED_PASSWORD.
const REFUSED_URLS: [&str; 3] = [
    "postgres://moot_user:s3cretPW@db.example:notaport/estate",
    "mysql://moot_user:s3cretPW@db.example/estate",
    "postgres://moot_user:s3cretPW@[::1/estate",
];

fn storage(url: &str) -> PostgresStorage {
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

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("ConnectionStringKit", 1, vec![])
}

/// The open path refuses each vector with
/// `StorageError::InvalidConfiguration`, whose reason reads `invalid
/// connection string: <reason>` (SPEC I-9a), and the error
/// carries neither the URL nor its password, in its Display or its Debug form.
#[test]
fn refused_url_error_carries_no_credential() {
    // Failure messages name the vector by its index in REFUSED_URLS and never
    // echo the URL, which carries a credential: a failing run must not print
    // the password into a log. The error text is not printed either, since
    // the leak under test is exactly what such a text would contain.
    for (index, url) in REFUSED_URLS.iter().enumerate() {
        let s = storage(url);
        let err = s.open(&schema()).expect_err("open must refuse a malformed URL");
        match &err {
            StorageError::InvalidConfiguration { reason } => assert!(
                reason.starts_with("invalid connection string: "),
                "refused URL #{index}: reason does not start with the SPEC I-9a prefix"
            ),
            _ => panic!("refused URL #{index}: expected StorageError::InvalidConfiguration"),
        }
        for text in [format!("{err}"), format!("{err:?}")] {
            assert!(
                !text.contains(REFUSED_PASSWORD),
                "refused URL #{index}: error text carries the password"
            );
            assert!(!text.contains(url), "refused URL #{index}: error text carries the URL");
        }
        let _ = s.close();
    }
}

/// A role whose password holds `@`, `:` and `/` opens an estate through a
/// URL carrying that password percent-encoded. The role name carries a
/// percent-encoded `-` too, so the user name is decoded as well.
// slow: live PostgreSQL test: it creates a database and a server role of its own on the test server, then drops the role; each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn percent_encoded_credentials_authenticate() {
    let Some(db) = TestDatabase::from_env("percent_encoded_credentials_authenticate") else {
        return;
    };
    let role = format!("moot-pw-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let mut admin = postgres::Client::connect(db.url(), postgres::NoTls).expect("admin client");
    // Role and password are fixed text and hex digits, never input; DDL
    // cannot take bind parameters. One DO block, so the role and its grant
    // are one transaction: a failed grant leaves no role behind on the
    // cluster.
    admin
        .batch_execute(&format!(
            "DO $$ BEGIN
               CREATE ROLE \"{role}\" LOGIN PASSWORD 'p@ss:w/rd';
               GRANT CREATE ON DATABASE \"{}\" TO \"{role}\";
             END $$;",
            db.name()
        ))
        .expect("create the role");

    // The base URL is postgresql://<user>:<pw>@<host:port>/<db>?...; swap
    // only the userinfo.
    let (scheme, rest) = db.url().split_once("://").expect("URL form");
    let (_, host_and_rest) = rest.split_once('@').expect("userinfo in the base URL");
    let encoded = format!(
        "{scheme}://{}:p%40ss%3Aw%2Frd@{host_and_rest}",
        role.replace('-', "%2D")
    );

    let s = storage(&encoded);
    let opened = s.open(&schema());
    let _ = s.close();
    // The role owns the estate schema the open created; drop what it owns in
    // this database before the role itself.
    admin
        .batch_execute(&format!("DROP OWNED BY \"{role}\"; DROP ROLE \"{role}\";"))
        .expect("drop the role");
    opened.expect("open with percent-encoded credentials");
}

#[test]
fn query_error_carries_no_connection_secret() {
    let s = storage("postgres://moot_user:s3cretPW@db.example:5432/estate");
    let err = s
        .row_store()
        .insert("s3cretPW table", BTreeMap::new())
        .expect_err("insert must refuse the table name");
    assert!(
        err == StorageError::InvalidIdentifier { name: "[REDACTED] table".into() },
        "query error is not the redacted InvalidIdentifier"
    );
    for text in [format!("{err}"), format!("{err:?}")] {
        assert!(!text.contains(REFUSED_PASSWORD), "query error text carries the password");
        assert!(text.contains("[REDACTED]"), "query error text does not carry [REDACTED]");
    }
    let _ = s.close();
}
