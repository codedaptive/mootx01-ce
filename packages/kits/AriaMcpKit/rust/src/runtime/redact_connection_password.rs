/// Masks the password in a connection string, so a `--mount` argument can be
/// named on a log line (S-223). Twin of Swift
/// `AriaResident.redactConnectionPassword` (`Sources/AriaResident/AriaResident+RedactConnectionPassword.swift`);
/// both ports apply the same rule and pass the same vectors
/// (`rust/tests/redact_connection_password_tests.rs`, `redact_connection_password_vector_*`).
///
/// The rule: find the first `=` or `://` in the text, whichever starts earlier.
/// With neither, the text is returned unchanged. Otherwise the text is kept up to
/// and including that marker and `***` follows, always, even when nothing follows
/// the marker: `host=h password=s3cret` is named `host=***`,
/// `postgres://u:s3cret@h/db` is named `postgres://***`, and `password=` is named
/// `password=***`.
///
/// The guarantee is that nothing after the first `=` or `://` survives. A
/// PostgreSQL connection string, in either of libpq's forms, can carry a password
/// in only two places: after a `=`, as a key-value value (under any key,
/// `password` and `sslpassword` alike), or after a `://`, in a URL's userinfo or
/// query (`postgresql://`, `jdbc:postgresql://`, any scheme). Every such place
/// lies past the first marker, so no fragment of a password survives, whatever
/// quoting, escaping, whitespace or percent-encoding the parser would apply to it.
/// A plain catalog name holds neither marker and is shown as given. Over-masking
/// is accepted: the host, database and every other key after the first marker are
/// masked with the password, and a path holding a `=` is masked past it.
pub fn redact_connection_password(text: &str) -> String {
    // Both markers are ASCII, so each end index is a char boundary and the slice
    // cannot split a UTF-8 sequence. They cannot start at the same byte, so the
    // earlier start is unambiguous.
    let equals = text.find('=').map(|start| (start, start + 1));
    let scheme = text.find("://").map(|start| (start, start + 3));
    match [equals, scheme].into_iter().flatten().min_by_key(|&(start, _)| start) {
        Some((_, kept_end)) => format!("{}***", &text[..kept_end]),
        None => text.to_owned(),
    }
}
