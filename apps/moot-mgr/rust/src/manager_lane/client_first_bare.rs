//! The SCRAM client-first-bare message (RFC 5802 §5.1). The lane's username is empty
//! (S-527 item 1).

/// "n=<saslname>,r=<nonce>", with `=` written `=3D` and `,` written `=2C` in the saslname.
pub(crate) fn client_first_bare(username: &str, nonce: &str) -> String {
    let saslname = username.replace('=', "=3D").replace(',', "=2C");
    format!("n={saslname},r={nonce}")
}
