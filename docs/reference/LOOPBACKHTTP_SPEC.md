---
title: LoopbackHTTP Specification
version: 3.1.1
status: active
description: Specifies the shared loopback-pinned HTTP/1.1 server primitive (POSIXSocket, HTTPRequest, HTTPResponse, SSEStream) used by the MOOTx01 resident daemons.
spec_type: kit
authors: MOOTx01 maintainers
date: 2026-12-28
relates_to:
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#23-loopback-http-boundary
  - docs/reference/LOOPBACKHTTP_INTERFACE.md
  - docs/reference/MOOT_MGR_SPEC.md
  - docs/reference/ARIA_MCP_SPEC.md
---

# LoopbackHTTP Specification

## 1. Purpose

`LoopbackHTTP` is the shared, zero-dependency, loopback-pinned HTTP/1.1 server
primitive for the MOOTx01 resident daemons. It provides:

1. **`POSIXSocket`**: TCP listening sockets (loopback-pinned by default, plus
   one explicit caller-chosen-address variant, see §4), Unix-domain listening
   sockets, and blocking read/write helpers, wrapping the system C socket API
   (libc / Darwin) with no external package.
2. **`HTTPRequest`**: a minimal HTTP/1.1 request parser (request line, headers,
   optional Content-Length body) with per-listener size limits, returning a
   request, a refusal status or a close (`readOutcome`), a head already read
   parsed on its own (`parseHead`), and `ContentLength`, the strict
   Content-Length value parse.
3. **`HTTPResponse`**: a general buffered response value (status + headers +
   body) the caller composes, with convenience constructors and a wire writer.
4. **`SSEStream`**: a Server-Sent-Events primitive that owns the
   `text/event-stream` framing while the consumer owns the stream source and the
   connection lifetime.

It is not a general-purpose HTTP server: there is no routing, no keep-alive on
buffered responses, no chunked transfer encoding, and no TLS.

It was extracted from moot-mgr (the loopback HTTP contract) so the resident
daemons share ONE audited loopback-bind implementation rather than hand-rolled
copies that drift. Current consumers:

| Consumer | Module | Surface used |
|---|---|---|
| moot-mgr monitor daemon (default port 4200) | `MootManager` (HTTP read API, UDS control channel) | loopback TCP listener, UDS listener, request parse, buffered responses, SSE |
| Resident HTTP MCP transport (default port 4242) | `AriaMcpKit` (`AriaMCP` HTTP server) | loopback TCP listener, request parse with a per-listener body cap, buffered responses, SSE head |
| mootx01 community daemon LAN serving | `MootCommunityDaemon` (LAN coordinator) | caller-chosen-address TCP listener (`listenAnyTCP`), request parse, buffered responses |

Edition-specific modules may also consume the UDS listener.

## 2. Module location

```
packages/libs/LoopbackHTTP/
├── Package.swift                           ← Swift package (swift-tools-version:6.2; macOS 27 / iOS 27)
├── Sources/LoopbackHTTP/
│   ├── HTTPRequest.swift                   ← HTTPRequest value, headerOWS, origin, wantsEventStream
│   ├── HTTPRequest+BearerToken.swift       ← bearerToken
│   ├── HTTPRequest+ReadOutcome.swift       ← readOutcome(fd:maxHeaderBytes:maxBodyBytes:): reads the head, parses it with parseHead, reads the body
│   ├── HTTPRequest+ParseHead.swift         ← parseHead(_:) (public): parseHeadThrowing as HTTPReadOutcome, every refusal .refused(status: 400)
│   ├── HTTPRequest+ParseHeadThrowing.swift ← parseHeadThrowing(_:) (public): a request head already read, or the HTTPHeadRefusal that refuses it
│   ├── HTTPRequest+BareLineBreak.swift     ← bareLineBreak(in:partial:) (public): the CR LF rule by byte, for a complete head or one still arriving
│   ├── HTTPRequest+ParseHeaders.swift      ← parseHeaders (internal): header lines and Content-Length framing; throws HTTPHeadRefusal
│   ├── HTTPRequest+Read.swift              ← read(fd:maxHeaderBytes:maxBodyBytes:), readOutcome as an optional
│   ├── HTTPReadOutcome.swift               ← HTTPReadOutcome: request, refused(status:), closed
│   ├── HTTPHeadRefusal.swift               ← HTTPHeadRefusal: why a head is refused, one case per PH-X class
│   ├── ContentLength.swift                 ← ContentLength: absent, length, invalid; parse(_:)
│   ├── HTTPRequest+FieldNameToken.swift    ← isFieldNameToken (public): the one RFC 9110 tchar rule
│   ├── HTTPRequest+ASCIILowercased.swift   ← asciiLowercased (internal): the A-Z fold
│   ├── HTTPResponse.swift                  ← HTTPResponse value and convenience constructors
│   ├── HTTPResponse+Send.swift             ← send(fd:) wire writer
│   ├── HTTPResponse+Reason.swift           ← reason(_:) table
│   ├── POSIXSocket.swift                   ← POSIXSocket namespace
│   ├── POSIXSocket+ListenLoopbackTCP.swift ← listenLoopbackTCP(port:)
│   ├── POSIXSocket+ListenAnyTCP.swift      ← listenAnyTCP(port:bindAddress:)
│   ├── POSIXSocket+ListenUnix.swift        ← listenUnix overloads
│   ├── POSIXSocket+AcceptOne.swift         ← acceptOne(_:) and its protect seam
│   ├── POSIXSocket+Recv.swift              ← recv(_:max:)
│   ├── POSIXSocket+SendAll.swift           ← sendAll(_:_:)
│   ├── SocketError.swift                   ← SocketError
│   ├── SSEStream.swift                     ← SSEStream framing
│   ├── UnixListenOps.swift                 ← listenUnix syscall seam (internal)
│   └── UnixListenStep.swift                ← listenUnix(path:onStep:) steps
├── Tests/Integration/LoopbackHTTPIntegrationTests/
│   ├── ListenAnyTCPTests.swift             ← V5.1 listenAnyTCP loopback bind and accept
│   ├── ListenLoopbackTCPTests.swift        ← loopback bind and accept
│   ├── ListenUnixTests.swift               ← V6.1 stale-file removal, 0600 mode, accept
│   ├── NoSigPipeTests.swift                ← SIGPIPE protection (Darwin only)
│   └── SocketPair.swift                    ← integration socketpair helper
└── Tests/LoopbackHTTPTests/
    ├── LoopbackHTTPTests.swift             ← wire-contract suite, SocketPair, readAllUTF8
    ├── HTTPRequest+ReadTests.swift         ← socketpair GET parse and POST body
    ├── HTTPResponse+SendTests.swift        ← socketpair buffered response
    ├── HTTPResponseTests.swift             ← socketpair notFound response
    ├── SSEStreamTests.swift                ← socketpair SSE head and data frame
    ├── WantsEventStreamTests.swift         ← wantsEventStream exact-match tests
    ├── HeaderCapTests.swift                ← maxHeaderBytes cap, counted through CRLFCRLF
    ├── BodyTruncationTests.swift           ← contentLength, isBodyTruncated, read nil for an invalid Content-Length
    ├── ContentLengthTests.swift            ← ContentLength.parse vectors
    ├── HTTPRequest+ReadOutcomeTests.swift  ← readOutcome: request, refused(400) and closed, over a socketpair
    ├── ReasonPhraseTests.swift             ← reason(_:) table and the status line
    ├── SSESendFramingTests.swift           ← send(_:) line splitting
    ├── SSECommentFramingTests.swift        ← sendComment(_:) framing
    ├── ListenAnyTCPBadAddressTests.swift   ← V5.2 listenAnyTCP unparseable-address rejection
    ├── ListenUnixTests.swift               ← listenUnix oversized-path rejection
    ├── ListenUnixOrderTests.swift          ← syscall order and cleanup with a recording fake
    ├── HTTPRequest+BearerTokenTests.swift  ← bearerToken scheme match by scalar and SP/HTAB trim
    ├── HTTPRequest+FieldNameTokenTests.swift ← refusal of non-token field names, over a socketpair
    ├── HTTPRequest+ParseHeadTests.swift    ← parseHead: accepted heads and each refusal, pure
    ├── HTTPRequest+ParseHeadThrowingTests.swift ← parseHeadThrowing: PH-X1 to PH-X9 pinned to their HTTPHeadRefusal, pure
    ├── HTTPRequest+BareLineBreakTests.swift ← bareLineBreak: partial and complete heads, pure
    ├── RequestParseTests.swift             ← request parsing, malformed head refusal, SP/HTAB trimming, defaults and recv
    └── ResponseSendTests.swift             ← response wire order and asset
```

## 3. Dependencies

None. `LoopbackHTTP` imports only `Foundation` and the platform socket module
(`Darwin` on Apple platforms, `Glibc` on Linux, via a `#if canImport(Glibc)`
guard). It is a floor-level platform-glue library; consumers depend on it
app→lib (downstream→upstream), never the reverse. No external (third-party)
packages.

## 4. Security boundary

- **Loopback only.** `POSIXSocket.listenLoopbackTCP` hard-pins `sin_addr` to
  `INADDR_LOOPBACK` (`127.0.0.1`), never `INADDR_ANY` / `0.0.0.0`. Off-host peers
  cannot reach a listener built on it (concepts §1.6).
- **Caller-chosen address, the only bind beyond loopback.**
  `POSIXSocket.listenAnyTCP(port:bindAddress:)` binds the IPv4 address the caller
  passes (parsed with `inet_pton`; an unparseable string throws
  `SocketError.syscall("inet_pton", EINVAL)`). Passing `"0.0.0.0"` exposes the
  listener on every interface; this is the community daemon's LAN serving path.
  Its caller MUST authenticate every request before routing. The library
  authenticates nothing (§6, I-1). The listener serves plain HTTP. Whether the
  LAN lane must use TLS is an open question, parked as `lan-tls`; this
  specification does not decide it.
- **UDS at 0600.** `POSIXSocket.listenUnix` removes any stale file at the path,
  then binds, `chmod`s the socket file to `0600` (owner-only), and listens, in
  that order. Filesystem permission bits are the access gate for a privileged
  channel. A path that does not fit `sun_path` throws `SocketError.pathTooLong`.
  The public `listenUnix(path:onStep:)` overload lets external tests observe and
  act between steps with a synchronous, non-escaping, non-throwing callback that
  receives only the step, never the fd. On success it reports `.bound` after bind
  and before chmod, `.ownerOnly` after chmod and before listen, and `.listening`
  after listen just before return, once each in order. Steps after a failed call
  are not reported. It has the same behavior, errors and cleanup as
  `listenUnix(path:)`, which supplies a no-op callback. The library always runs
  its chmod to 0600 after `.bound` returns and before listen; the caller cannot
  skip it or choose its mode. A callback may itself change the file mode; the
  library does not re-check it.
- **No SIGPIPE on peer hang-up.** `acceptOne` sets `SO_NOSIGPIPE` on each
  accepted fd on Darwin; `sendAll` passes `MSG_NOSIGNAL` on Linux. On a
  connection accepted through `acceptOne`, a peer that closes mid-write
  surfaces as `sendAll` returning `false`, never as a signal that kills the
  daemon (I-6). If `SO_NOSIGPIPE` cannot be set, `acceptOne` closes the
  refused fd and accepts again within the same call (fail closed), so it never
  returns an unprotected fd. It returns `nil` only when the accept syscall
  itself fails, including interrupt; no caller migration is required.
- **No transport-layer auth.** See §6.

## 5. Response / streaming seam

The response surface is a general value, not a fixed set of consumer-specific
cases (the loopback HTTP contract, condition 1):

- `HTTPResponse` is `{ status: Int, headers: [String:String], body: Data }`.
  Convenience constructors (`.json`, `.asset`, `.notFound`) build common shapes
  without being the only shapes a consumer can produce. `send(fd:)` computes
  `Content-Length` from the body, dropping every caller key whose lowercased name
  is `content-length` (field names are case-insensitive, RFC 9110 §5.1). It emits
  an exact-key `Content-Type` if supplied, then `Content-Length`, then remaining
  caller keys sorted by Swift String ordering (including other spellings of `Content-Type`),
  and always appends `Connection: close`. A caller `Connection` header in any
  spelling is emitted in the sorted section and does not suppress the trailing
  `Connection: close`. `.asset` sets `Cache-Control: no-store` to tell browsers
  and caches not to store the response.
- `HTTPResponse.headerRefusal()` / `header_refusal()` is pure and returns an
  optional `HTTPResponseHeaderRefusal` naming the caller key it refuses:
  `invalidName` for an empty name or one that is not an RFC 9110 token, and
  `invalidValue` for a value holding CR, LF or NUL. `send(fd:)` checks it first
  and fails closed: a refused response is replaced by a fixed
  `500 Internal Server Error` with no caller headers, an empty body, and only
  `Content-Length: 0` and `Connection: close`. A caller may check
  `headerRefusal()` itself before `send`; the signature of `send` does not
  change (ADR 0264). Status: not built in either port.
- The status line's reason phrase comes from `HTTPResponse.reason(_:)`. It maps
  these statuses to their standard phrases: 200 OK, 201 Created, 202 Accepted,
  204 No Content, 301 Moved Permanently, 302 Found, 304 Not Modified,
  400 Bad Request, 401 Unauthorized, 403 Forbidden, 404 Not Found,
  405 Method Not Allowed, 408 Request Timeout, 409 Conflict,
  413 Payload Too Large, 415 Unsupported Media Type, 421 Misdirected Request,
  429 Too Many Requests, 500 Internal Server Error, 501 Not Implemented,
  502 Bad Gateway, 503 Service Unavailable, 504 Gateway Timeout. Any other
  status returns `Unknown`.
- SSE is a separate `SSEStream`: the library owns the wire framing (the
  `text/event-stream` response head and the frame encoding); the consumer owns
  the stream's source, cadence, lifetime, and fd close. A buffered response
  never carries a "keep open" sentinel.
  - `send(_:)` splits the payload at each CRLF, LF or CR. It writes one
    `data: ` line per segment and ends the frame with a blank line. A trailing
    break yields a final empty `data: ` line. Other characters, including
    U+2028, are written verbatim. For example, `a\nb` and `a\r\nb` both frame as
    `data: a` / `data: b` / blank line, and `a\n` frames as `data: a` /
    `data: ` / blank line.
  - `sendComment(_:)` writes the same split with a `: ` prefix on each line,
    then a blank line. For example `: heartbeat` is a keep-alive comment, and
    `ping` frames as `: ping` and a blank line. Consumers send comment frames
    through `sendComment(_:)`, not through `POSIXSocket.sendAll`.

## 6. Edition-neutral, auth-free invariant

No authentication, authorization, token, Origin, or OAuth logic lives in this
library (the loopback HTTP contract, condition 3). `HTTPRequest` exposes `bearerToken`
and `origin` as read-only conveniences for a consumer to inspect; the decision to
accept or reject is the consumer's, composed above the transport. This keeps the
same binary shipping unchanged in Community Edition (loopback, no auth) and
Enterprise Edition (whose v2 remote/OAuth layer composes above this transport).

**Browser-facing consumers MUST validate Host and Origin.** The library checks
neither header. A consumer that serves HTTP to a browser MUST:

1. Refuse a request whose `Host` header is present and non-empty and is not a
   loopback host, before routing or any SSE upgrade. This is the DNS-rebinding
   defence. A page on another domain that is re-pointed at 127.0.0.1 is
   same-origin to the browser and usually sends no `Origin` header, so an
   `Origin` check alone does not stop it.
2. Refuse a request whose `Origin` is present and not loopback on SSE, on
   sensitive reads, and on every state-changing method. Browsers send `Origin`
   on non-GET requests, so this also covers a rebound POST.
3. Never return `Access-Control-Allow-Origin` for a non-loopback origin.

A loopback host is `127.0.0.1`, `localhost` (in any letter case) or `[::1]`,
with or without a port. Anything else is non-loopback. For `Origin`, the test
applies to the host of the origin URL.

`HTTPRequest.wantsEventStream` is true when the `Accept` header contains
`text/event-stream`, or when the query string, split on `&`, contains the exact
parameter `stream=1`. Near misses such as `stream=10`, `mystream=1` or
`xstream=1` do not match. A browser SSE request via `?stream=1` is a plain GET,
so no CORS preflight fires, and a page on another origin can open an SSE
connection to a loopback listener that the browser can reach. Rule 2 is the
defence; the transport does not enforce it.

## 7. Request limits

`HTTPRequest.read(fd:maxHeaderBytes:maxBodyBytes:)` takes per-listener size caps
(the loopback HTTP contract, condition 2). Both default to `64 * 1024`.

- **Header cap.** `maxHeaderBytes` bounds the header block, counted through and
  including the blank line that terminates it (CRLFCRLF). A block whose counted
  size exceeds the cap returns nil. Body bytes that arrive in the same socket
  read do not count toward the cap. A peer that closes before the terminating
  blank line also returns nil.
- **Body and `contentLength`.** `HTTPRequest.contentLength` is the declared
  Content-Length, and 0 when the header is absent or declares 0. An invalid or
  differing repeated Content-Length refuses the request (below), so it never
  reaches the field. The body is read up to `maxBodyBytes` and truncated to
  that cap, not rejected. `isBodyTruncated` is true when
  `contentLength > body.count`. A peer that closes before sending the declared
  body yields a short body, not a refusal, and `isBodyTruncated` is true for it.
  A consumer that must not act on a truncated body checks `isBodyTruncated` and
  rejects the request, for example with 413, before acting on it.
- **Outcome.** `HTTPRequest.readOutcome(fd:maxHeaderBytes:maxBodyBytes:)` takes
  the same caps and returns an `HTTPReadOutcome`: `.request`, `.refused(status:)`
  or `.closed`. `.closed` is a socket error, an EOF before the terminating blank
  line, or a header block over the cap: the read stops without draining the
  head, and the consumer closes without answering. `.refused(status: 400)` is
  every malformed head listed under Parsing rules; the consumer answers 400 and
  closes. `read` returns the request for `.request` and nil for `.refused` and
  `.closed`, so a consumer of `read` closes without answering in both cases.
- **Head parse.** `HTTPRequest.parseHeadThrowing(_:)` takes the head bytes through the
  CRLF CRLF that ends it and applies the Parsing rules below. It returns the
  request with an empty body and the declared `contentLength`, or throws the
  `HTTPHeadRefusal` for the first refusal, checked in this order:
  `missingTerminator` (the head does not end in CRLF CRLF), `notUTF8`, `bareLF`
  or `bareCR` (from `bareLineBreak`), `shortRequestLine`, then the reason of the
  first refused header line: `obsFold`, `invalidFieldName`,
  `invalidContentLength`, `differingContentLength` or `transferEncoding` (a
  header line named Transfer-Encoding in any case, whatever its value; none of
  these servers decodes a chunked body, so the head is refused with 400 rather
  than read under Content-Length; ADR 0264). Status: `transferEncoding` is not
  built in either port; today a Transfer-Encoding line is accepted and the body
  is read by Content-Length. `HTTPRequest.parseHead(_:)`
  is the same parse as an `HTTPReadOutcome`: `.request`, or
  `.refused(status: 400)` for every refusal; it never returns `.closed`.
  `readOutcome` parses each head it reads within `maxHeaderBytes` with
  `parseHead`, so the wire answer is 400 for every reason.
  `HTTPRequest.isFieldNameToken(_:)` is the public token rule the field-name
  check uses.
- **Bare CR or LF.** `HTTPRequest.bareLineBreak(in:partial:)` is the head's one
  line-break rule, by byte: it gives `bareLF` for the first LF not immediately
  preceded by CR (an LF as the first byte included) and `bareCR` for the first
  CR followed by any byte other than LF, whichever comes first, and nil when
  there is none. A CR as the last byte is `bareCR` for a complete head
  (`partial: false`) and not a refusal for a head still arriving
  (`partial: true`), since its LF may be the next byte. Being by byte, it judges
  a head that is not yet valid UTF-8 or is cut mid-scalar; CR and LF never occur
  inside a UTF-8 multibyte sequence. `parseHeadThrowing` uses it with
  `partial: false`.

Parsing rules:

- The head is split and searched by Unicode scalar, never by Swift Character
  (grapheme), so a combining mark after SP, `?` or `:` does not hide the
  separator. Only CRLF ends a line.
- The request line splits at SP and must have at least a method and a target.
  The HTTP version token is not checked.
- The target splits into `path` and `query` at the first `?`.
- Each header line splits at its first `:`. The field name, the scalars before
  it, must be an RFC 9110 token (1*tchar, §5.6.2: ASCII letters, digits and
  ``! # $ % & ' * + - . ^ _ ` | ~``); names fold ASCII A-Z to a-z. Header values
  are trimmed of SP and HTAB only (other whitespace is kept). `bearerToken`
  matches the scheme `bearer ` by Unicode scalar, ignoring ASCII case only, and
  trims its token of SP and HTAB only. A repeated header keeps its last value,
  except Content-Length (below).
- `readOutcome` and `parseHead` return `.refused(status: 400)`, `parseHeadThrowing` throws
  the matching `HTTPHeadRefusal`, and `read` returns nil, for a
  head that is not UTF-8; for a CR or LF in the head (request line or header
  lines) that is not part of a CRLF pair; for a request line without a method
  and a target; for a header line that starts with SP or HTAB (obs-fold,
  RFC 9112 §5.2); for a header line whose field name is not a token: empty, or
  holding SP, HTAB, a combining mark, any non-ASCII scalar or any other
  non-tchar anywhere in it (RFC 9110 §5.1, §5.6.2; RFC 9112 §5.1); for a
  Content-Length value that is not valid; and for Content-Length repeated with
  differing values (RFC 9112 §6.3). A line with no `:` that does not start with
  SP or HTAB is skipped.
- Content-Length is parsed by `ContentLength.parse`: the value is trimmed of SP
  and HTAB, then must be 1*DIGIT (ASCII `0`-`9` only, no sign) whose value fits
  in Int (RFC 9110 §8.6). Empty, a sign, an inner space, non-ASCII digits,
  padding other than SP and HTAB (U+00A0, U+3000) and overflow are invalid.
  Repeats are compared by value, so `5` and `005` agree and are accepted.
- The body is read only when the declared Content-Length is greater than 0;
  otherwise it is empty.
- Socket timeouts (`SO_RCVTIMEO`) are set by the consumer, not by this library.

## 8. Ports

`LoopbackHTTP` ships in Swift and in Rust (crate `loopback-http`, `rust/` beside
the Swift package; ADR 0038). The Rust port has the same contract as the Swift
one: the same loopback pin and caller-chosen-address listener (§ 4), the same
request parse, refusals and limits (§ 7), the same buffered response and SSE
framing (§ 5), on `std::net` and the platform socket calls, with no third-party
crate. The socket code (`POSIXSocket` with `UnixListenStep` and `SocketError`,
`SSEStream`, and the socket reads and sends on `HTTPRequest` and `HTTPResponse`)
is Unix only; the plain HTTP types build on every platform. Its tests are the twins of the Swift suite (§ 9), with raw-socket wire
tests of § 5 and § 7. ServingLib's Rust half (SERVINGLIB_SPEC) is its first
consumer.

The Host and Origin checks are a consumer's (§ 6), so their vectors stay with
the consumers. moot-mgr's Rust port keeps its own `std::net` read API
(`apps/moot-mgr/rust/src/http_read_api/`) and its wire-conformance gate, the
vectors T1-T14 on its own host (`tests/integration/http_gate_tests.rs`, T1-T13,
and `tests/integration/event_stream_tests.rs`, T14a and T14b).

## 9. Tests

The unit group has 73 test functions in 20 Swift Testing suites on Darwin and
Linux: 67 in 19 under `Tests/LoopbackHTTPTests/` and 6 in 1 under
`Tests/LoopbackHTTPPublicSurfaceTests/`. Run it with
`make test-one DIR=packages/libs/LoopbackHTTP`.

The integration group under `Tests/Integration/LoopbackHTTPIntegrationTests/`
has 10 tests in 4 suites on Darwin and 3 in 3 on Linux, where `NoSigPipeTests` is
compiled out. Run it with
`make test-one DIR=packages/libs/LoopbackHTTP GROUP=integration`.

### Unit group

| File | Tests | Covers |
|---|---|---|
| `LoopbackHTTPTests.swift` | 0 | the `LoopbackHTTPTests` wire-contract suite, whose tests are in the four extension files below, and the `SocketPair` and `readAllUTF8` helpers |
| `HTTPRequest+ReadTests.swift` | 2 | the wire contract over a connected `socketpair`: GET parse with the convenience accessors, and a POST body read up to Content-Length |
| `HTTPResponse+SendTests.swift` | 1 | a buffered response's status line, headers and body over a `socketpair` |
| `HTTPResponseTests.swift` | 1 | `notFound` as a 404 JSON response over a `socketpair` |
| `SSEStreamTests.swift` | 1 | the SSE head and a `data:` frame over a `socketpair` |
| `WantsEventStreamTests.swift` | 10 | the §6 `stream=1` exact-parameter rule: 5 positive and 5 negative cases |
| `HeaderCapTests.swift` | 5 | the §7 header cap, counted through CRLFCRLF: a block at the cap parses, one byte over is rejected, body bytes after the terminator do not count, and the two no-terminator cases return nil (EOF before the terminator under the cap; more than `maxHeaderBytes` with no terminator, without reading further) |
| `BodyTruncationTests.swift` | 7 | `contentLength` and `isBodyTruncated` (§7); `read` is nil for an invalid Content-Length (`-5`, `abc`) and for differing repeats |
| `ContentLengthTests.swift` | 1 | §7 `ContentLength.parse` over 23 vectors (CL-1 to CL-23): digits in range, SP/HTAB trim, sign, inner space, U+00A0 and U+3000 padding, non-ASCII digit, overflow, empty, absent |
| `HTTPRequest+ReadOutcomeTests.swift` | 2 | §7 `readOutcome` over 21 vectors (RO-1 to RO-21): request, refused(400) for each malformed head, invalid and differing Content-Length, closed for EOF and the header cap; the accepted fields for absent and identical repeated Content-Length |
| `ReasonPhraseTests.swift` | 3 | the §5 reason table and the status line on the wire |
| `SSESendFramingTests.swift` | 1 | §5 `send(_:)` line splitting, over 7 vectors |
| `SSECommentFramingTests.swift` | 1 | §5 `sendComment(_:)` framing, over 7 vectors |
| `ListenAnyTCPBadAddressTests.swift` | 1 | §4 `listenAnyTCP`: rejection of an unparseable address; the socket it opens is closed before bind |
| `ListenUnixTests.swift` | 1 | §4 `listenUnix`: oversized-path rejection (`pathTooLong`): the socket it opens is closed before bind |
| `ListenUnixOrderTests.swift` | 6 | Recording fake, Darwin and Linux: unlink → socket → bind → `.bound` → chmod(path, 0600) → `.ownerOnly` → listen(fd, 16) → `.listening`; chmod and listen failures close and unlink, bind failure closes without unlinking, socket failure stops, oversized path closes before bind |
| `RequestParseTests.swift` | 11 | §7 request line, header normalization and duplicates, refusal of header lines with leading or pre-colon SP/HTAB or an empty name, refusal of a bare CR or LF in the head, scalar splitting of the request line, target and header lines, SP/HTAB-only trimming of values, first `?`, positive Content-Length, default 64 KiB caps, recv error and EOF, and absent or non-Bearer accessors |
| `HTTPRequest+FieldNameTokenTests.swift` | 3 | §7 field names: `read` is nil for a name that is not a token, over 12 vectors (SP, HTAB, combining mark, non-ASCII, DEL, `"`, `(`), a name of every tchar is accepted, and `isFieldNameToken` directly over 9 vectors (TK-1 to TK-9) |
| `HTTPRequest+ParseHeadTests.swift` | 2 | §7 `parseHead`: accepted heads PH-1 to PH-5 (last repeat wins, equal Content-Length repeats, a line without a colon skipped, scalar split, extra SP, Data slice) and refusals PH-X1 to PH-X9 (not UTF-8, bare LF, bare CR, one-part request line, obs-fold, non-token name, invalid and differing Content-Length, no CRLF CRLF) |
| `HTTPRequest+ParseHeadThrowingTests.swift` | 1 | §7 `parseHeadThrowing`: refusals PH-X1 to PH-X9 each pinned to its `HTTPHeadRefusal` case, an accepted head's fields, and a bare LF reported before a non-token name, over 11 vectors |
| `HTTPRequest+BareLineBreakTests.swift` | 1 | §7 `bareLineBreak(in:partial:)` over 26 vectors (BL-1 to BL-26): partial heads with and without a trailing CR, bare LF and bare CR before the end, an LF first byte, empty, non-UTF-8 and cut UTF-8 bytes, the PH-1 to PH-5 and PH-X2/PH-X3 complete heads in both modes, a Data slice, first violation by position |
| `HTTPRequest+BearerTokenTests.swift` | 1 | §6 `bearerToken`: the `bearer ` scheme matched by scalar with ASCII-only case folding, and the SP/HTAB-only token trim, over 10 vectors |
| `ResponseSendTests.swift` | 5 | §5 exact header order, Content-Length override in any letter case, caller Connection and trailing Connection: close; `.asset` 200 and Cache-Control no-store |

### Integration group

| File | Tests | Covers |
|---|---|---|
| `ListenAnyTCPTests.swift` | 1 | §4 `listenAnyTCP` V5.1: loopback bind on an OS-assigned port and accept |
| `ListenLoopbackTCPTests.swift` | 1 | §4 I-1: `listenLoopbackTCP` binds 127.0.0.1, read back with `getsockname`, replaces port 0 and accepts |
| `ListenUnixTests.swift` | 1 | V6.1: stale-file removal, mode 0600 with process-wide `umask(0)`, and accepting a connection |
| `NoSigPipeTests.swift` | 7 | I-6 fail closed, Darwin only: `applyNoSigPipe` failure and success, `acceptOne` protection, refusal and accept failure; `sendAll` and SSE `writeHead`, `send` and `sendComment` return false on a peer-closed accepted connection |

`LoopbackHTTPTests` (its tests in `HTTPRequest+ReadTests.swift`,
`HTTPResponse+SendTests.swift`, `HTTPResponseTests.swift` and
`SSEStreamTests.swift`), `HeaderCapTests`, `BodyTruncationTests`,
`ReasonPhraseTests`, `SSESendFramingTests`, `SSECommentFramingTests`,
`RequestParseTests`, `HTTPRequestFieldNameTokenTests`, `HTTPRequestReadOutcomeTests` and `ResponseSendTests` in the unit group use a connected
`socketpair` from the `SocketPair` helper in `LoopbackHTTPTests.swift`.
`WantsEventStreamTests`, `ContentLengthTests`, `HTTPRequestBearerTokenTests`, `HTTPRequestParseHeadTests`, `HTTPRequestParseHeadThrowingTests` and `HTTPRequestBareLineBreakTests` are pure-function suites. Integration `ListenAnyTCPTests`
and `ListenLoopbackTCPTests` bind real TCP listeners; the latter uses
`listenLoopbackTCP`. Unit `ListenAnyTCPBadAddressTests` and `ListenUnixTests`
each open a socket that is closed before bind. In the integration group, `ListenUnixTests` V6.1 and
`NoSigPipeTests` bind real UDS listeners through `listenUnix`.
`NoSigPipeTests` also uses a `socketpair` for its `applyNoSigPipe` success case
and a pipe for its failure case. Never close a socketpair fd twice; observe a
handed-away fd's close from an end the test owns, not by inspecting its number.

### Rust port

The Rust unit group has 72 tests, in `rust/tests/main.rs` and its three
modules: `request` (22), `socket` (8) and `wire` (42). Each test file twins the
Swift suite of the same name, in snake case (`content_length_tests.rs` for
`ContentLengthTests.swift`); the public-surface suite's twin is
`request/http_request_public_surface_tests.rs`. Run it with
`make test-one DIR=packages/libs/LoopbackHTTP/rust`.

The Rust integration group is the test target in `rust/tests/integration/`
(`test = false`): 13 tests on Darwin and 6 on Linux, where `no_sig_pipe` is
compiled out. Run it with
`make test-one DIR=packages/libs/LoopbackHTTP/rust GROUP=integration`.

| File | Tests | Covers |
|---|---|---|
| `socket/listen_any_tcp_tests.rs` | 1 | twin of `ListenAnyTCPTests` |
| `socket/listen_loopback_tcp_tests.rs` | 1 | twin of `ListenLoopbackTCPTests` |
| `socket/listen_unix_tests.rs` | 1 | twin of the integration `ListenUnixTests` (V6.1) |
| `wire/header_cap_tests.rs` | 1 | the §7 header cap V1.5; in this group because it checks elapsed time |
| `wire/no_sig_pipe_tests.rs` | 7 | twin of `NoSigPipeTests`, Darwin only |
| `wire/raw_socket_wire_tests.rs` | 2 | the §7 outcomes and the §5 response and SSE bytes over a real loopback listener, from a raw TCP client |

## 10. Invariants

- **I-1**: `listenLoopbackTCP` and `listenUnix` bind loopback or a 0600 UDS only.
  Binding beyond loopback happens only through `listenAnyTCP`, and its caller
  MUST authenticate every request before routing. The library itself
  authenticates nothing.
- **I-2**: No authentication/authorization/Origin/OAuth logic in this library.
- **I-3**: `HTTPResponse` is a general value; SSE framing is owned here, stream
  source and lifetime are owned by the consumer.
- **I-4**: Request size caps are per-listener parameters, not hardcoded.
- **I-5**: Zero external dependencies: Swift with the platform socket module,
  Rust with `std::net` and the platform socket calls (§ 8).
- **I-6**: On a connection accepted through `acceptOne`, a peer hang-up never
  raises SIGPIPE (`SO_NOSIGPIPE` at accept on Darwin, `MSG_NOSIGNAL` at send on
  Linux). On Darwin, a failed `SO_NOSIGPIPE` closes the refused fd and
  `acceptOne` accepts again within the same call, never returning an unprotected
  fd. `nil` means only the accept syscall failed, including interrupt. On Darwin,
  `sendAll` on an fd obtained any other way has no SIGPIPE protection.
- **I-7**: Through `listenUnix(path:)`, a UDS socket file is `0600` before
  `listen` is called. With `listenUnix(path:onStep:)`, the library applies
  `chmod(path, 0600)` after `.bound` returns and before `listen`; the mode value
  cannot be chosen and the chmod cannot be skipped. A callback that changes the
  file's mode itself is the caller's own act.

## 11. Known gaps between this specification and the code

None.
