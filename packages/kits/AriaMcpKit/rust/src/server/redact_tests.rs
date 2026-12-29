// codechi:test zut
use super::redact_postgres_url;

#[test]
fn redact_postgres_url_returns_host_or_configured() {
    for (url, expected) in [
        ("postgres://user:secret@db.example.com:5432/estate", "db.example.com"),
        ("postgres://db.example.com/estate", "db.example.com"),
        ("postgresql://u:p@h:5432/db", "h"),
        ("not a url", "configured"),
        ("postgres://u@h?password=s3cret", "h"),
        ("postgres://h?password=s3cret", "h"),
        ("postgres://u:s3cret@h:5432?sslmode=require", "h"),
        ("host=h password=ab://cd", "configured"),
        ("postgres://u:p@s/s@h/db", "configured"),
    ] {
        assert_eq!(redact_postgres_url(url), expected, "{url}");
    }
}
