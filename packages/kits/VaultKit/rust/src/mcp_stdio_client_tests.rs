// codechi:test zit
use super::*;
use std::io::BufRead;
use std::process::{Command, Stdio};

/// Direct `Command` spawning passes a semicolon in an argument literally;
/// `connect` reports an I/O error for a nonexistent binary rather than
/// falling back to a shell.
#[test]
fn connect_spawns_without_shell_metacharacter_interpretation() {
    // A semicolon in a path argument would be interpreted as a command
    // separator by `sh -c`, producing empty output. Direct argv passes it
    // to the program literally. /bin/echo is present on both macOS and
    // Linux and echoes one line.
    let metachar_arg = "/tmp/palace;echo-injected";
    let mut child = Command::new("/bin/echo")
        .arg(metachar_arg)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn /bin/echo");
    let mut reader = std::io::BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).expect("read");
    child.wait().expect("wait");
    // `/bin/echo`, spawned by direct `Command` argv (not through `connect`),
    // must print the argument literally, semicolon included.
    assert!(
        line.trim() == metachar_arg,
        "expected '{metachar_arg}', got '{}'",
        line.trim()
    );

    // connect() must fail to spawn a nonexistent binary, not panic or fall
    // back to a shell.
    let err = McpStdioClient::connect(
        "this-binary-does-not-exist-in-the-test-environment",
        &["--palace", "/tmp/test-palace;injected"],
        &[("MEMPALACE_PALACE_PATH", "/tmp/test-palace;injected")],
    );
    assert!(
        matches!(err, Err(McpClientError::Io(_))),
        "spawn of nonexistent binary must yield McpClientError::Io, not a shell fallback"
    );
}
