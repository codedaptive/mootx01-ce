//! commands/models/curl_https.rs — the https fetch through curl, with the `--write-out` status line
//! it reads back (shared by the manifest load and the tarball fetch).

use std::io::Read;
use std::path::Path;
use std::process::Command;

use super::{copy_capped, FetchError};
use crate::core::release::CURL_TIMEOUTS;

/// Fetch an https URL with curl, refusing any other scheme, redirects
/// included (`--proto =https --proto-redir =https`), and stopping a transfer
/// past `limit` bytes. `--max-filesize` refuses a stated length past it at
/// once; curl before 8.4 ignores it when the length is not stated (a chunked
/// response), so the body is also read here through `copy_capped`, which stops
/// the transfer and kills curl past the cap whatever curl's version. With
/// `destination` the body goes to that file (removed when refused); otherwise
/// it is returned. Only an HTTP 200 answer is kept (`HTTP_STATUS_WRITE_OUT`).
/// `curl` names the program (`"curl"` but in tests).
///
/// `curl` and `tar` are found on PATH, as the binary release path finds them:
/// the Rust port runs on Linux distributions that place them differently and
/// on Windows, which ships both in System32.
pub(super) fn curl_https(curl: &std::ffi::OsStr, url: &str, destination: Option<&Path>, limit: u64) -> Result<Vec<u8>, FetchError> {
    use std::process::Stdio;
    // `-q` first: the user's ~/.curlrc is not read, so it cannot turn off TLS
    // verification or the scheme pins for a fetch whose bytes it pins.
    let mut child = Command::new(curl)
        .args(["-q", "--proto", "=https", "--proto-redir", "=https", "-fsSL", "--max-filesize", &limit.to_string()])
        .args(CURL_TIMEOUTS)
        .args(["--write-out", HTTP_STATUS_WRITE_OUT])
        .arg(url).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| FetchError::from(format!("cannot run curl: {e}")))?;
    let mut stderr = child.stderr.take().expect("piped");
    let errors = std::thread::spawn(move || { let mut text = String::new(); let _ = stderr.read_to_string(&mut text); text });
    let mut stdout = child.stdout.take().expect("piped");
    let copied = match destination {
        Some(path) => std::fs::File::create(path).map_err(|e| format!("the download could not be written: {e}"))
            .and_then(|mut file| copy_capped(&mut stdout, &mut file, limit)).map(|_| Vec::new()),
        None => { let mut body = Vec::new(); copy_capped(&mut stdout, &mut body, limit).map(|_| body) }
    };
    // The read end is closed before the wait, so a producer still writing gets
    // EPIPE rather than blocking on a pipe nobody reads.
    drop(stdout);
    if copied.is_err() { let _ = child.kill(); }
    let status = child.wait().map_err(|e| FetchError::from(format!("curl did not finish: {e}")))?;
    let (errors, http_status) = http_status(&errors.join().unwrap_or_default());
    // The status curl states, carried on the refusal: a 404 is a release the
    // repository does not carry (the required-model step names it). `-f`
    // makes curl exit 22 on a status of 400 or more, and the `--write-out`
    // line is still written then, so that arm carries it too. curl states
    // `000` when no response arrived, which is no status; a 200 is not
    // carried, because only a refused answer needs its status stated.
    let stated = http_status.as_deref().and_then(|code| code.parse::<u16>().ok()).filter(|code| *code != 0 && *code != 200);
    let refuse = |reason: String| -> Result<Vec<u8>, FetchError> {
        if let Some(path) = destination { let _ = std::fs::remove_file(path); }
        Err(FetchError { reason, http_status: stated })
    };
    match copied {
        Err(reason) => refuse(reason),
        Ok(_) if !status.success() => refuse(errors.trim().to_string()),
        // Exactly 200: `-f` alone lets every status below 400 through (a 204
        // with no body, a 206 partial range), and a body pinned by its sha256 is
        // only ever a whole 200 answer.
        Ok(_) if http_status.as_deref() != Some("200") =>
            refuse(format!("the server answered {}", http_status.unwrap_or_else(|| "nothing".into()))),
        Ok(body) => Ok(body),
    }
}

/// curl's `--write-out` for the final response's status: on stderr
/// (`%{stderr}`, curl 7.63 and later), so the body on stdout stays exactly
/// the body, on a line of its own that `http_status` reads back.
const HTTP_STATUS_WRITE_OUT: &str = "%{stderr}\nmoot-http-status %{http_code}\n";

/// curl's stderr without the `HTTP_STATUS_WRITE_OUT` line, and the status
/// that line states (the last one, after any redirect), if any.
pub(crate) fn http_status(stderr: &str) -> (String, Option<String>) {
    let mut status = None;
    let mut rest = Vec::new();
    for line in stderr.lines() {
        match line.strip_prefix("moot-http-status ") {
            Some(code) => status = Some(code.trim().to_string()),
            None => rest.push(line),
        }
    }
    (rest.join("\n"), status)
}
