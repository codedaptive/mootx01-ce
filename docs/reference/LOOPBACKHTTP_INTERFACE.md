---
title: LoopbackHTTP Interface
version: 3.1.0
status: active
description: "Public API surface of the LoopbackHTTP kit: the loopback-pinned POSIX socket and HTTP/SSE transport primitives."
spec_type: kit
authors: MOOTx01 maintainers
date: 2026-12-14
relates_to:
  - docs/reference/LOOPBACKHTTP_SPEC.md
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#23-loopback-http-boundary
---

# LoopbackHTTP Interface

The public API surface of `LoopbackHTTP`, in Swift and in Rust. The Swift API
comes first; §Rust below gives the Rust surface of the same contract.

---

## Swift

### `POSIXSocket`

```swift
public enum POSIXSocket {

    /// Bind a TCP listening socket to 127.0.0.1:port and start listening.
    /// Hard-pinned to INADDR_LOOPBACK; never INADDR_ANY. port 0 = OS-assigned.
    public static func listenLoopbackTCP(port: UInt16) throws -> (fd: Int32, port: UInt16)

    /// Bind a TCP listening socket to the caller-supplied IPv4 address and
    /// start listening. "0.0.0.0" exposes every interface (LAN serving); the
    /// listener serves plain HTTP. "127.0.0.1" is equivalent to
    /// listenLoopbackTCP. This is the only bind beyond loopback. The caller MUST
    /// authenticate every request before routing; the library authenticates
    /// nothing. An address inet_pton cannot parse throws
    /// SocketError.syscall("inet_pton", EINVAL). port 0 = OS-assigned.
    /// See LOOPBACKHTTP_SPEC §4 and §10 (I-1).
    public static func listenAnyTCP(port: UInt16, bindAddress: String) throws -> (fd: Int32, port: UInt16)

    /// Bind a Unix-domain listening socket at `path` and chmod it to 0600
    /// before listen. Throws SocketError.pathTooLong if `path` does not fit
    /// sun_path. Any stale file at `path` is unlinked first, so a leftover socket from
    /// a crashed run cannot block the bind.
    public static func listenUnix(path: String) throws -> Int32

    /// Same behavior, errors and cleanup as listenUnix(path:), with synchronous,
    /// non-escaping, non-throwing step callbacks for external tests. On success
    /// each step is reported once in order; steps after a failed call are omitted.
    /// The callback receives no fd. The library always chmods the path to 0600
    /// after .bound returns and before listen; the caller cannot skip that chmod
    /// or choose its mode. A callback may change the mode itself, and the library
    /// does not re-check it. The original overload uses a no-op callback.
    public static func listenUnix(path: String, onStep: (UnixListenStep) -> Void) throws -> Int32

    /// Accept one protected connection on a listening fd, or nil only when the
    /// accept syscall itself fails, including interrupt.
    /// On Darwin, each accepted fd is marked SO_NOSIGPIPE so that a peer close
    /// during a write surfaces as sendAll returning false (EPIPE) rather than
    /// raising SIGPIPE and killing the process. On Linux, MSG_NOSIGNAL is
    /// passed in sendAll instead (SO_NOSIGPIPE does not exist on Linux).
    /// If SO_NOSIGPIPE cannot be set on Darwin, the refused fd is closed and
    /// acceptance continues within this call (fail closed). An unprotected fd
    /// is never returned; callers need no integration change.
    public static func acceptOne(_ listenFD: Int32) -> Int32?

    /// Read up to `max` bytes. Empty Data on EOF; nil on error.
    public static func recv(_ fd: Int32, max: Int) -> Data?

    /// Write all of `data` to the fd. Returns true on success. A peer-closed
    /// connection returns false (EPIPE) rather than raising SIGPIPE — Darwin
    /// fds are marked SO_NOSIGPIPE at accept; Linux passes MSG_NOSIGNAL here.
    @discardableResult
    public static func sendAll(_ fd: Int32, _ data: Data) -> Bool
}
```

### `UnixListenStep`

```swift
public enum UnixListenStep: Sendable, Equatable {
    /// bind succeeded; chmod has not run and the socket is not listening.
    case bound
    /// The library's chmod(path, 0600) succeeded; listen has not been called.
    case ownerOnly
    /// listen succeeded, immediately before return.
    case listening
}
```

### `SocketError`

```swift
public enum SocketError: Error, Sendable, Equatable {
    /// A named syscall failed with this errno.
    case syscall(String, Int32)
    /// The UDS path did not fit the fixed sun_path buffer.
    case pathTooLong
}
```

### `HTTPRequest`

```swift
public struct HTTPRequest: Sendable {
    public let method: String
    public let path: String          // without the query string
    public let query: String         // raw, after '?', or ""
    public let headers: [String: String]   // names are ASCII tokens, A-Z folded to a-z
    public let body: Data                  // up to maxBodyBytes; may be shorter than contentLength
    /// Declared Content-Length; 0 when the header is absent or declares 0. A
    /// request whose Content-Length is not valid is refused, so it never
    /// reaches this field. Not capped by maxBodyBytes.
    public let contentLength: Int

    public init(method: String, path: String, query: String,
                headers: [String: String], body: Data, contentLength: Int = 0)

    /// True when the declared body is longer than the bytes read:
    /// `contentLength > body.count`. Set for a body cut by maxBodyBytes and for
    /// a body cut short by EOF.
    public var isBodyTruncated: Bool { get }

    /// RFC 9110 OWS: SP and HTAB only (S-672). The set trimmed from header
    /// values and the Bearer token. A header line that starts with one is
    /// refused (RFC 9112 §5.2); one in a field name is refused by the token rule.
    public static let headerOWS: CharacterSet

    /// Bearer token from Authorization, or nil. The "bearer " prefix is matched
    /// by Unicode scalar, ASCII case-insensitive; the token is the rest, trimmed
    /// of SP and HTAB. Convenience only — the accept/reject decision is the
    /// consumer's, never this library's.
    public var bearerToken: String? { get }

    /// Origin header value, or nil. Convenience only.
    public var origin: String? { get }

    /// True if the Accept header contains text/event-stream, or the query,
    /// split on '&', contains the exact parameter "stream=1" ("stream=10" and
    /// "mystream=1" do not match).
    public var wantsEventStream: Bool { get }

    /// Read and parse one request from `fd`. Header/body caps are per-listener
    /// (defaults 64 KiB each).
    /// .closed: a socket error, EOF before the end of the headers, or a header
    /// block whose size, counted through its terminating CRLFCRLF, exceeds
    /// maxHeaderBytes. Body bytes read in the same socket read do not count
    /// toward the header cap.
    /// .refused(status: 400): a head that is not UTF-8, a CR or LF in the head
    /// that is not part of a CR LF pair, a request line without a method and a
    /// target, a header line that starts with SP or HTAB (obs-fold,
    /// RFC 9112 §5.2), a field name that is not a token (1*tchar, RFC 9110
    /// §5.6.2): an empty name, or any scalar outside tchar anywhere in it,
    /// including SP, HTAB, a combining mark or any non-ASCII scalar; a
    /// Content-Length that ContentLength.parse gives as .invalid; or
    /// Content-Length repeated with differing values (RFC 9112 §6.3). Repeats
    /// with the same value are accepted, compared by value ("5" and "005").
    /// .request otherwise. The head is split and searched by Unicode scalar, so
    /// a combining mark after SP, '?' or ':' does not hide the separator.
    /// Header names fold ASCII A-Z to a-z; values are trimmed of SP and HTAB.
    /// A body over maxBodyBytes is truncated to the cap, not rejected; an early
    /// EOF yields a short body. Check `isBodyTruncated` before acting on the
    /// body (LOOPBACKHTTP_SPEC §7). The head is parsed by parseHead; the body
    /// is read after it.
    public static func readOutcome(
        fd: Int32,
        maxHeaderBytes: Int = 64 * 1024,
        maxBodyBytes: Int = 64 * 1024
    ) -> HTTPReadOutcome

    /// readOutcome's request for .request; nil for .refused and .closed, so a
    /// caller of read cannot tell a refusal from a closed connection.
    public static func read(
        fd: Int32,
        maxHeaderBytes: Int = 64 * 1024,
        maxBodyBytes: Int = 64 * 1024
    ) -> HTTPRequest?

    /// parseHeadThrowing(head) as an outcome: .request with its request, or
    /// .refused(status: 400) for every HTTPHeadRefusal it throws. Same results
    /// as parseHeadThrowing for every head; the reason is dropped. Never .closed.
    public static func parseHead(_ head: Data) -> HTTPReadOutcome

    /// Parse a request head: the bytes through the CRLFCRLF that ends it. No
    /// socket and no body. Returns the request with method, path, query and
    /// headers, `body` empty and `contentLength` the declared length (0 when
    /// absent), so a request that declares a body has isBodyTruncated true;
    /// the caller attaches the body. Throws the first refusal, checked in this
    /// order: .missingTerminator; .notUTF8; bareLineBreak(in: head,
    /// partial: false)'s .bareLF or .bareCR; .shortRequestLine; then the reason
    /// for the first refused header line, in line order (.obsFold,
    /// .invalidFieldName, .invalidContentLength or .differingContentLength).
    /// Same splitting, folding, trimming and last-repeat-wins rules as
    /// readOutcome; a header line without a colon is skipped.
    public static func parseHeadThrowing(_ head: Data) throws(HTTPHeadRefusal) -> HTTPRequest

    /// The first bare line break in `head`, by byte position: .bareLF for an
    /// LF not immediately preceded by CR (an LF as the first byte is bare);
    /// .bareCR for a CR immediately followed by any byte other than LF. A CR
    /// that is the last byte is .bareCR when `partial` is false and no refusal
    /// when `partial` is true, since its LF may be the next byte to arrive.
    /// nil otherwise, empty Data included; never any case but .bareLF or
    /// .bareCR. Judged by byte, so it works on a head not yet valid UTF-8 or
    /// cut mid-scalar; CR and LF never occur inside a UTF-8 multibyte sequence.
    /// `partial: true` is for a head still arriving (every byte so far from its
    /// first, no CRLFCRLF yet); `partial: false` for a complete head. It does
    /// not look for CRLFCRLF: pass only head bytes.
    public static func bareLineBreak(in head: Data, partial: Bool) -> HTTPHeadRefusal?

    /// True when `name` is non-empty and every scalar is an RFC 9110 §5.6.2
    /// tchar. The library's one definition of a field-name token.
    public static func isFieldNameToken<S: Collection>(_ name: S) -> Bool
        where S.Element == Unicode.Scalar
}
```

### `ContentLength`

```swift
public enum ContentLength: Sendable, Equatable {
    /// No Content-Length header.
    case absent
    /// A valid declared length.
    case length(Int)
    /// A value that is not 1*DIGIT or does not fit in Int (RFC 9110 §8.6).
    case invalid

    /// nil gives .absent. The value is trimmed of SP and HTAB, then 1*DIGIT
    /// (ASCII 0-9 only, no sign) that fits in Int gives .length(n). Anything
    /// else gives .invalid: empty after the trim, a sign, non-ASCII digits,
    /// padding other than SP and HTAB (U+00A0, U+3000), or overflow.
    public static func parse(_ value: String?) -> ContentLength
}
```

### `HTTPReadOutcome`

Returned by `HTTPRequest.readOutcome` and `HTTPRequest.parseHead`. parseHead
returns only `.request` or `.refused`, never `.closed`. `.refused` carries
the status only; `HTTPRequest.parseHeadThrowing` gives the reason for a
refused head as an `HTTPHeadRefusal`.

```swift
public enum HTTPReadOutcome: Sendable {
    /// A parsed request.
    case request(HTTPRequest)
    /// The consumer answers this status and closes the connection.
    case refused(status: Int)
    /// The consumer closes the connection without answering.
    case closed
}
```

### `HTTPHeadRefusal`

Why a request head is refused: thrown by `HTTPRequest.parseHeadThrowing`;
`HTTPRequest.bareLineBreak(in:partial:)` returns only `.bareLF` or `.bareCR`.
`parseHead` and `readOutcome` answer every case with `.refused(status: 400)`.
Adding a case later is a breaking (major) change for consumers that switch
over it exhaustively.

```swift
public enum HTTPHeadRefusal: Error, Sendable, Equatable, Hashable {
    /// PH-X9: the head does not end in CR LF CR LF.
    case missingTerminator
    /// PH-X1: the head bytes are not UTF-8.
    case notUTF8
    /// PH-X2: an LF not immediately preceded by CR.
    case bareLF
    /// PH-X3: a CR not immediately followed by LF.
    case bareCR
    /// PH-X4: the request line has fewer than two SP-separated parts.
    case shortRequestLine
    /// PH-X5: a header line starts with SP or HTAB (obs-fold, RFC 9112 §5.2).
    case obsFold
    /// PH-X6: a field name is not a token (isFieldNameToken is false).
    case invalidFieldName
    /// PH-X7: ContentLength.parse gives .invalid for a Content-Length value.
    case invalidContentLength
    /// PH-X8: a valid Content-Length whose length differs from an earlier one
    /// (RFC 9112 §6.3).
    case differingContentLength
}
```

### `HTTPResponse`

```swift
public struct HTTPResponse: Sendable {
    public var status: Int
    public var headers: [String: String]
    public var body: Data

    public init(status: Int, headers: [String: String] = [:], body: Data = Data())

    /// A JSON response (sets Content-Type: application/json).
    public static func json(status: Int, body: Data) -> HTTPResponse

    /// A 200 static asset with Cache-Control: no-store.
    public static func asset(contentType: String, body: Data) -> HTTPResponse

    /// A 404 with {"error":"not_found"}.
    public static var notFound: HTTPResponse { get }

    /// Serialize and write to `fd`. Content-Length is computed from the body;
    /// every caller key whose lowercased name is content-length is dropped
    /// (field names are case-insensitive, RFC 9110 §5.1). The exact-key
    /// Content-Type, if supplied, comes first, then Content-Length, then remaining
    /// caller keys sorted by Swift String ordering, including other Content-Type spellings.
    /// Connection: close is always appended; a caller Connection header in any
    /// spelling appears in the sorted section and does not suppress it.
    public func send(fd: Int32)

    /// Reason phrase for the status line: the standard phrase for 200, 201, 202,
    /// 204, 301, 302, 304, 400, 401, 403, 404, 405, 408, 409, 413, 415, 421,
    /// 429, 500, 501, 502, 503 and 504. Any other status returns "Unknown"
    /// (LOOPBACKHTTP_SPEC §5).
    public static func reason(_ status: Int) -> String
}
```

### `SSEStream`

```swift
public struct SSEStream: Sendable {
    public let fd: Int32
    public init(fd: Int32)

    /// Write the SSE response head (200 + text/event-stream + no-cache +
    /// keep-alive). Call once before any frame. False if the peer is gone.
    @discardableResult
    public func writeHead() -> Bool

    /// Send one SSE `data:` frame. The payload is split at each CRLF, LF or CR;
    /// each segment is written as its own `data: ` line, and the frame ends with
    /// a blank line. A trailing break yields a final empty `data: ` line. Other
    /// characters, including U+2028, are written verbatim. False on write
    /// failure. Example: "a\nb" writes "data: a\ndata: b\n\n".
    @discardableResult
    public func send(_ payload: String) -> Bool

    /// Send one SSE comment frame, for example a keep-alive. The text is split
    /// the same way as `send`; each segment is written as a `: ` line, and the
    /// frame ends with a blank line. Example: "ping" writes ": ping\n\n".
    /// False on write failure.
    @discardableResult
    public func sendComment(_ text: String) -> Bool
}
```

---

## Rust

Crate `loopback-http` (library `loopback_http`) at `packages/libs/LoopbackHTTP/rust`.
The socket code is Unix only: `POSIXSocket`, `UnixListenStep`, `SocketError`,
the test seams `UnixListenOps` and `SystemUnixListenOps`, `SSEStream`,
`HTTPRequest::read`, `HTTPRequest::read_outcome` and `HTTPResponse::send` exist
only on Unix targets. The plain HTTP types (`HTTPRequest` parsing and
accessors, `HTTPReadOutcome`, `HTTPHeadRefusal`, `ContentLength`,
`HTTPResponse` and `HTTPResponse::reason`) need only `std` and build on every
platform. No dependencies: `std` and the platform socket calls declared
`extern "C"`. It has the same contract as the Swift API above
(LOOPBACKHTTP_SPEC §8): the type names are the Swift names and the members are
snake_case. Every item below is re-exported at the crate root. Socket file
descriptors are `std::os::unix::io::RawFd`; `Data` is `&[u8]` in and
`Vec<u8>` out; `Int` status codes are `u16`.

### `POSIXSocket`

```rust
pub struct POSIXSocket;

impl POSIXSocket {
    // Same pin, backlog and port-0 behavior as listenLoopbackTCP.
    pub fn listen_loopback_tcp(port: u16) -> Result<(RawFd, u16), SocketError>;
    // Same as listenAnyTCP; the caller MUST authenticate every request.
    pub fn listen_any_tcp(port: u16, bind_address: &str) -> Result<(RawFd, u16), SocketError>;
    // Same as listenUnix(path:): 0600 before listen, stale file unlinked first.
    pub fn listen_unix(path: &str) -> Result<RawFd, SocketError>;
    // Same as listenUnix(path:onStep:); the callback is FnMut, not escaping.
    pub fn listen_unix_on_step(
        path: &str,
        on_step: impl FnMut(UnixListenStep),
    ) -> Result<RawFd, SocketError>;
    // None only when the accept syscall fails; fail closed on Darwin.
    pub fn accept_one(listen_fd: RawFd) -> Option<RawFd>;
    // Some(empty) on EOF; None on error.
    pub fn recv(fd: RawFd, max: usize) -> Option<Vec<u8>>;
    // false on a peer-closed connection (EPIPE), never SIGPIPE on an
    // accept_one fd. Not #[must_use]: the result may be ignored.
    pub fn send_all(fd: RawFd, data: &[u8]) -> bool;
}
```

### `UnixListenStep` and `SocketError`

```rust
pub enum UnixListenStep { Bound, OwnerOnly, Listening }   // Debug, Clone, Copy, PartialEq, Eq, Hash

pub enum SocketError {                                    // Debug, Clone, PartialEq, Eq, Error
    Syscall(String, i32),
    PathTooLong,
}
```

`SocketError` implements `Display` ("`<name> failed with errno <n>`" and "Unix
socket path does not fit sun_path"). That text is Rust only.

### `HTTPRequest`

```rust
pub struct HTTPRequest {                                  // Debug, Clone, PartialEq, Eq
    pub method: String,
    pub path: String,                                     // without the query string
    pub query: String,                                    // raw, after '?', or ""
    pub headers: HashMap<String, String>,                 // names folded A-Z to a-z
    pub body: Vec<u8>,
    pub content_length: i64,
}

impl HTTPRequest {
    pub const HEADER_OWS: [char; 2];                      // [' ', '\t']
    pub const DEFAULT_MAX_HEADER_BYTES: usize;            // 64 * 1024
    pub const DEFAULT_MAX_BODY_BYTES: usize;              // 64 * 1024

    pub fn new(method: String, path: String, query: String,
               headers: HashMap<String, String>, body: Vec<u8>,
               content_length: i64) -> HTTPRequest;
    pub fn is_body_truncated(&self) -> bool;
    pub fn origin(&self) -> Option<&str>;
    pub fn wants_event_stream(&self) -> bool;
    pub fn bearer_token(&self) -> Option<String>;
    pub fn is_field_name_token(name: &str) -> bool;
    pub fn bare_line_break(head: &[u8], partial: bool) -> Option<HTTPHeadRefusal>;
    pub fn parse_head_throwing(head: &[u8]) -> Result<HTTPRequest, HTTPHeadRefusal>;
    pub fn parse_head(head: &[u8]) -> HTTPReadOutcome;
    pub fn read_outcome(fd: RawFd, max_header_bytes: usize, max_body_bytes: usize) -> HTTPReadOutcome;
    pub fn read(fd: RawFd, max_header_bytes: usize, max_body_bytes: usize) -> Option<HTTPRequest>;
}
```

`new` has no default for `content_length`: pass it. `read_outcome` and `read`
have no default arguments; pass `HTTPRequest::DEFAULT_MAX_HEADER_BYTES` and
`HTTPRequest::DEFAULT_MAX_BODY_BYTES` for the defaults. `HEADER_OWS` is an array
of the two characters, trimmed with `trim_matches`. The refusal order, the
header-cap rule, the body truncation and the `wants_event_stream` match are those
documented on the Swift members above.

### `ContentLength`, `HTTPReadOutcome` and `HTTPHeadRefusal`

```rust
pub enum ContentLength {                                  // Debug, Clone, Copy, PartialEq, Eq, Hash
    Absent,
    Length(i64),
    Invalid,
}
impl ContentLength {
    pub fn parse(value: Option<&str>) -> ContentLength;
}

pub enum HTTPReadOutcome {                                // Debug, Clone, PartialEq, Eq
    Request(HTTPRequest),
    Refused { status: u16 },
    Closed,
}

pub enum HTTPHeadRefusal {                                // Debug, Clone, Copy, PartialEq, Eq, Hash, Error
    MissingTerminator, NotUTF8, BareLF, BareCR, ShortRequestLine,
    ObsFold, InvalidFieldName, InvalidContentLength, DifferingContentLength,
}
```

`HTTPHeadRefusal` has the nine Swift cases in the Swift order, and `Display`
prints the Swift case name (`missingTerminator`, `notUTF8`, ...). Adding a case
is a breaking change here as well.

### `HTTPResponse` and `SSEStream`

```rust
pub struct HTTPResponse {                                 // Debug, Clone, PartialEq, Eq
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}
impl HTTPResponse {
    pub fn new(status: u16, headers: HashMap<String, String>, body: Vec<u8>) -> HTTPResponse;
    pub fn json(status: u16, body: Vec<u8>) -> HTTPResponse;
    pub fn asset(content_type: &str, body: Vec<u8>) -> HTTPResponse;
    pub fn not_found() -> HTTPResponse;
    pub fn send(&self, fd: RawFd);
    pub fn reason(status: u16) -> &'static str;
}

pub struct SSEStream { pub fd: RawFd }                    // Debug, Clone, Copy, PartialEq, Eq
impl SSEStream {
    pub fn new(fd: RawFd) -> SSEStream;
    pub fn write_head(&self) -> bool;
    pub fn send(&self, payload: &str) -> bool;
    pub fn send_comment(&self, text: &str) -> bool;
}
```

`HTTPResponse::send` orders the head as the Swift `send(fd:)` does: an
exact-key `Content-Type`, then `Content-Length`, then the remaining keys sorted
by byte order (`str` ordering), then `Connection: close`. The sorted section
therefore follows Rust `str` ordering where Swift follows Swift `String` ordering;
the two agree on ASCII keys.

### Differences from Swift

- A bind address with an interior NUL is refused as `Syscall("inet_pton", EINVAL)`.
- `Display` text on `SocketError` and `HTTPHeadRefusal` (Swift has none).
- The default caps are constants (`DEFAULT_MAX_HEADER_BYTES`,
  `DEFAULT_MAX_BODY_BYTES`), not default arguments.
- `content_length` is `i64` and `status` is `u16`; Swift uses `Int`.

### Test seams

`#[doc(hidden)] pub` items that tests use (they are `internal` in Swift, and not
part of the contract): `POSIXSocket::listen_unix_with_ops`, the trait
`UnixListenOps` and `SystemUnixListenOps`, `POSIXSocket::accept_one_protected`
and `POSIXSocket::apply_no_sig_pipe`.

### OS-specific behavior

- Darwin sets `SO_NOSIGPIPE` on each fd at `accept_one`; Linux passes
  `MSG_NOSIGNAL` in `send_all` (`send`), and `apply_no_sig_pipe` returns true.
  The constants are in `src/socket/sys_darwin.rs` and `src/socket/sys_linux.rs`.
- The Linux constants (`MSG_NOSIGNAL`, `sun_path` length, struct sizes) are
  not yet proven on Linux.

---

## Swift/Rust Concordance

`LoopbackHTTP` ships in both ports (LOOPBACKHTTP_SPEC §8). The Rust tests
twin the Swift suites by file name (`rust/tests/`). The Host and Origin vectors
T1-T14 stay with moot-mgr, whose Rust port keeps its own `std::net` read API and
its gate: `apps/moot-mgr/rust/tests/integration/http_gate_tests.rs` runs T1-T13
and `apps/moot-mgr/rust/tests/integration/event_stream_tests.rs` runs T14a and
T14b.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| POSIX socket namespace | `POSIXSocket` | `POSIXSocket` | public | Swift caseless enum; Rust unit struct with associated functions; `Int32` fd is `RawFd`; `throws` is `Result<_, SocketError>`; `nil` is `None` | `listen_unix_order_tests`, `listen_unix_tests`, `listen_any_tcp_bad_address_tests` | Mirrored |
| Unix listen step | `UnixListenStep` | `UnixListenStep` | public enum | cases `.bound`, `.ownerOnly`, `.listening` are `Bound`, `OwnerOnly`, `Listening` | `ListenUnixOrderTests` / `listen_unix_order_tests` | Mirrored |
| Socket error | `SocketError` | `SocketError` | public enum | `.syscall(String, Int32)` is `Syscall(String, i32)`; adds `Display` | `ListenUnixOrderTests` / `listen_unix_order_tests` | Mirrored |
| HTTP request wire type | `HTTPRequest` | `HTTPRequest` | public struct | camelCase members are snake_case; `contentLength` is `i64`; `headerOWS` is `HEADER_OWS`; default caps are constants | `RequestParseTests` / `request_parse_tests`, `BodyTruncationTests` / `body_truncation_tests`, `HeaderCapTests` / `header_cap_tests`, `WantsEventStreamTests` / `wants_event_stream_tests` | Mirrored |
| Content-Length value | `ContentLength` | `ContentLength` | public enum | `.length(Int)` is `Length(i64)` | `ContentLengthTests` / `content_length_tests` | Mirrored |
| HTTP read outcome | `HTTPReadOutcome` | `HTTPReadOutcome` | public enum | `.refused(status: Int)` is `Refused { status: u16 }` | `HTTPRequest+ReadOutcomeTests` / `http_request_read_outcome_tests` | Mirrored |
| HTTP head refusal reason | `HTTPHeadRefusal` | `HTTPHeadRefusal` | public enum | nine cases in the same order; adds `Display` | `HTTPRequest+ParseHeadThrowingTests` / `http_request_parse_head_throwing_tests` | Mirrored |
| HTTP response wire type | `HTTPResponse` | `HTTPResponse` | public struct | `status` is `u16`; `notFound` is `not_found()` | `ResponseSendTests` / `response_send_tests`, `ReasonPhraseTests` / `reason_phrase_tests` | Mirrored |
| Server-sent events stream | `SSEStream` | `SSEStream` | public struct | `writeHead`, `send`, `sendComment` are `write_head`, `send`, `send_comment` | `SSESendFramingTests` / `sse_send_framing_tests`, `SSECommentFramingTests` / `sse_comment_framing_tests` | Mirrored |

Rust test files named in the Test/vector column are under `rust/tests/request/`,
`rust/tests/socket/` and `rust/tests/wire/`; the raw-socket wire tests and the
real-socket twins are under `rust/tests/integration/`.

---
