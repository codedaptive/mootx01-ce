# LOOPBACKHTTP changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from LOOPBACKHTTP_INTERFACE.md on 2026-11-11

### 1.3.0 -- 2026-11-10

- 2026-11-09 — agent-a6f5b1857742b4ba4: LoopbackHTTP adds `POSIXSocket.listenUnix(path:onStep:)` and `UnixListenStep`, which report bind, the owner-only chmod and listen, in that order, to a synchronous callback so external tests can observe the steps. The existing `listenUnix(path:)` keeps its behaviour, and an internal syscall seam lets a unit test pin the order and its failure cleanup.

Added: enum UnixListenStep (packages/libs/LoopbackHTTP/Sources/LoopbackHTTP/POSIXSocket.swift).

### 1.2.5 -- 2026-11-08
Corrected `send(fd:)` to override Content-Length in any letter case and documented the exact-key Content-Type slot and header order. No signature change. Kept in step with LOOPBACKHTTP_SPEC 1.2.5 and its test inventory.

### 1.2.4 -- 2026-11-08
No surface change. Kept in step with LOOPBACKHTTP_SPEC 1.2.4 and its test inventory.

### 1.2.3 -- 2026-11-01
Corrected `acceptOne`'s acceptance contract: a failed Darwin SO_NOSIGPIPE closes the refused connection and acceptance continues iteratively within the same call; `nil` means only the accept syscall failed, including interrupt (LOOPBACKHTTP_SPEC §4, I-6). No public signature, parameter or return-type change and no caller migration. The Swift-only S-235 carve-out is unchanged. Kept in step with LOOPBACKHTTP_SPEC 1.2.3 and its refusal-retry regression coverage.

### 1.2.2 -- 2026-10-29
`acceptOne` documents that it fails closed: when SO_NOSIGPIPE cannot be set on Darwin, the accepted fd is closed and `nil` is returned (LOOPBACKHTTP_SPEC 1.2.2 §4, I-6). No signature, parameter or return-type change; the accept logic sits behind an internal seam, which is not public surface. §Rust states that moot-mgr has a Rust port that does not link this library and runs the shared T1-T13 wire vectors; the Swift-only carve-out stands (ruling S-235, LOOPBACKHTTP_SPEC §8).

### 1.2.1 -- 2026-10-18
No surface change. This version is kept in step with LOOPBACKHTTP_SPEC 1.2.1, whose §2 and §9 now list `ListenUnixTests.swift` and the corrected test counts. No signature, parameter, return, or wire-behaviour change.

### 1.2.0 -- 2026-10-18
Added `HTTPRequest.contentLength` (declared Content-Length, 0 when absent or not positive) as a trailing `init` parameter defaulting to 0, and the computed `isBodyTruncated`. Added `SSEStream.sendComment(_:)` for comment frames. Documented `send(_:)` splitting a payload at CRLF, LF and CR, the `reason(_:)` table with its `Unknown` fallback, the header cap counted through CRLFCRLF, and the plain-HTTP and caller-authenticates rules for `listenAnyTCP` (LOOPBACKHTTP_SPEC §4, §5, §7, §10).

### 1.1.0 -- 2026-10-14
Added the public `POSIXSocket.listenAnyTCP(port:bindAddress:)`, which was in the code and missing here. Documented the following behaviour: the exact `stream=1` parameter match in `wantsEventStream`; the header-cap, truncation and short-body results of `read`; the trailing `Connection: close` in `send(fd:)`; the `"OK"` fallback in `reason(_:)`; the single-line payload rule for `SSEStream.send`; `pathTooLong` with chmod-before-listen for `listenUnix`; and the exact header-cap behaviour of `read`, including the overshoot defect (LOOPBACKHTTP_SPEC §11). Corrected the `date` front matter. The version now matches LOOPBACKHTTP_SPEC: both documents carry the kit version.

### 1.0.1 -- 2026-07-16
Added SIGPIPE-suppression note to `acceptOne` and `sendAll` (SO_NOSIGPIPE on Darwin / MSG_NOSIGNAL on Linux). Added stale-file-removal note to `listenUnix`. No API changes.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from LOOPBACKHTTP_SPEC.md on 2026-11-11

### 1.3.0 -- 2026-11-10

- 2026-11-09 — agent-a6f5b1857742b4ba4: LoopbackHTTP adds `POSIXSocket.listenUnix(path:onStep:)` and `UnixListenStep`, which report bind, the owner-only chmod and listen, in that order, to a synchronous callback so external tests can observe the steps. The existing `listenUnix(path:)` keeps its behaviour, and an internal syscall seam lets a unit test pin the order and its failure cleanup.

Added: enum UnixListenStep (packages/libs/LoopbackHTTP/Sources/LoopbackHTTP/POSIXSocket.swift).

### 1.2.5 -- 2026-11-08
Corrected `send(fd:)` to override caller-supplied Content-Length in any letter case, as §5 required. No signature change.

- §5 specifies the exact-key `Content-Type` slot and remaining header order.
- §9 records 56 tests in 13 suites on Darwin, 49 in 12 on Linux, including Content-Length override coverage.

### 1.2.4 -- 2026-11-08
Test inventory only; no behaviour or surface change. Two duplicate tests are removed.

- §2 lists `RequestParseTests`, `ResponseSendTests` and `ListenLoopbackTCPTests`.
- §9 records §7 request parsing, limits and socket reads; §5 response serialization and assets; §4 loopback binding and Unix path limits; and I-6 peer-closed writes. There are 53 tests in 13 suites on Darwin, 46 in 12 on Linux.

### 1.2.3 -- 2026-11-01
Corrected `acceptOne` retry behaviour without changing its public signature or requiring caller migration.

- §4 and §10 I-6: a refused connection is closed and acceptance continues iteratively within the same call; `nil` means only the accept syscall failed, including interrupt. Protection retains close ownership, so refused fd numbers are not touched again.
- §9: 42 tests in 10 suites on Darwin (37 in 9 on Linux). Five `NoSigPipeTests` preserve protection failure/success and public acceptance coverage, prove refusal-then-next-protected-connection with peer EOF and data, and verify `nil` on an actual accept failure using a nonblocking listener.
- §8 preserves the Swift-only carve-out and S-235 re-review trigger.

### 1.2.2 -- 2026-10-29
`acceptOne` fails closed when `SO_NOSIGPIPE` cannot be set. No signature change.

- §2 adds `NoSigPipeTests.swift` to the module tree.
- §4 and §10 I-6: on Darwin, a failed `SO_NOSIGPIPE` closes the accepted fd and `acceptOne` returns `nil`; it never returns an unprotected fd. The option is applied through the internal `POSIXSocket.applyNoSigPipe(_:)`, which the public `acceptOne(_:)` passes to the internal seam `acceptOne(_:protect:)`.
- §8: moot-mgr has a Rust port (`apps/moot-mgr/rust`) that does not link this library and runs the shared T1-T13 wire vectors in `tests/http_gate_tests.rs` (T14 is Swift-only, moot-mgr's BUG-1). The Swift-only carve-out stands (ruling S-235). The re-review trigger is a Rust consumer without a wire-conformance gate.
- §9: 41 tests in 10 suites on Darwin (37 in 9 on Linux). `NoSigPipeTests` (4 tests, Darwin only) covers `applyNoSigPipe` on a pipe fd (failure, seen as `EPIPE` on the write end) and a `socketpair` fd (success), and `acceptOne` on a real UDS listener: the public call sets `SO_NOSIGPIPE`, and a refused protect step returns `nil` with the server end closed.
- §11: no rows are open at this version.

### 1.2.1 -- 2026-10-18
Corrected the test list to match the code and recorded the `listenUnix` test. No behaviour change.

- §2 adds `ListenUnixTests.swift` to the module tree.
- §9: 37 tests in 9 suites. `HeaderCapTests` is 5 tests, adding the two no-terminator cases. `ListenUnixTests` (1 test) covers `listenUnix`: stale-file removal, mode 0600, and an accepted client connection. The `socketpair` sentence names the six files that use it and no others. The `listenUnix` no-test statement is replaced: `ListenAnyTCPTests` and `ListenUnixTests` bind real listeners, and `listenLoopbackTCP` is exercised only by the AriaMcpKit suite.

### 1.2.0 -- 2026-10-18
Aligned the specification with ruling R-86 and with the code's wire contract:

- §4 and §10 I-1: `listenLoopbackTCP` and `listenUnix` bind loopback or a 0600 UDS only. `listenAnyTCP` is the only bind beyond loopback; its caller must authenticate every request, and the listener serves plain HTTP. The TLS question is parked as `lan-tls`.
- §5: the reason-phrase table is listed, with `Unknown` for any other status. `send(_:)` splits a payload at CRLF, LF and CR, and `sendComment(_:)` is documented as the way to send comment frames.
- §6: the browser-facing Host and Origin rules are stated as MUST requirements on the consumer, replacing the Origin-only note.
- §7: the header cap is measured through CRLFCRLF. `contentLength` and `isBodyTruncated` are documented.
- §9: the test list covers all eight test files: 34 tests in 8 suites.
- §11: no rows are open at this version.

### 1.1.0 -- 2026-10-14
Brought the specification up to date with the code. All changes are additive:

- §1 and §4 document `POSIXSocket.listenAnyTCP(port:bindAddress:)` (a caller-chosen bind address, used for LAN serving) and the SIGPIPE suppression.
- §1 lists the current consumers: moot-mgr, the AriaMcpKit HTTP transport, and the community daemon's LAN coordinator.
- §2 adds `WantsEventStreamTests.swift` and the macOS 27 / iOS 27 floor.
- §5 states the trailing `Connection: close`, the reason-phrase requirement, and the rule that an SSE payload is a single line.
- §6 states that `stream=1` must match as an exact parameter.
- §7 states the parsing, truncation and short-body rules, and the header-cap requirement, which the code does not fully enforce.
- §4 and §10 I-6 scope SIGPIPE suppression to connections accepted through `acceptOne`.
- §9 corrects the count to 17 tests in two suites.
- §10 adds I-6 and I-7 and records that the code does not hold I-1.
- New §11 lists the open gaps: I-1 against `listenAnyTCP`, the `"OK"` reason fallback for 202/204/405/409/415/421/503, and header-cap overshoot.

The version now matches LOOPBACKHTTP_INTERFACE: both documents carry the kit version.

### 1.0.2 -- 2026-07-16
Added CSRF note to §6 (auth-free invariant): SSE `?stream=1` requests bypass CORS preflight; consumers MUST validate `request.origin` before upgrading to an event stream. No invariant changes: this documents existing required behavior that was only in the source doccomments.

### 1.0.1 -- 2026-06-15
Corrected the moot-mgr daemon port from the retired debug port `7077` to its current default `4200` (the mootx01 daemon default is `4242`). Both are defaults that hunt upward to the next free port if the base is already bound.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 1.3.1 -- 2026-11-11

- agent-a7338b05999576a34: Move LoopbackHTTP real-TCP tests to the integration target; bad-address test stays unit

## 2.0.0 -- 2026-11-22

- 2026-11-22 — agent-afe0beee1628ca769 (no K or R id recorded): LoopbackHTTP's wire layer is split into one symbol or extension per file (POSIXSocket.swift and HTTPWire.swift become sixteen source files; the unit tests of the suite move into their own files). Moves only; no behaviour change. The zone AGENTS.md map and its unit-test list follow the new files; three comments (the HTTPRequest header, the listenUnix observation doc, and a test's citation of the TCP bad-address path) are corrected to the code.

## 3.0.0 -- 2026-11-28

- 2026-11-22 — qyzurvowkqvxxqkzvkzkszpopmpxwmol (LoopbackHTTP, S-672): the request parser strips only spaces and tabs as optional whitespace around a header value, as the spec states; other whitespace is no longer trimmed. Tested in RequestParseTests.
- pqokzrnksskqpzvpxownskzxwqltxkur: LoopbackHTTP: make HTTPRequest.headerOWS public; refuse malformed header lines; parse the request head by Unicode scalar, fold field names ASCII-only, refuse bare CR or LF
- rslquylwrtqvumpyzwskrlvlmvtxvtzl: orc: header-ows spec lines and public copies. LOOPBACKHTTP_SPEC states the hardened head read (only CRLF ends a line, names as written with ASCII-only folding, nil for a bare CR or LF, obs-fold, an empty name or SP/HTAB before the colon) and its test counts. MOOT_MGR_SPEC puts the header-name token check ahead of Host, Origin and body, adds the malformed-head no-response rule for both ports, and states the Bearer scheme is matched without ASCII case. The public copies of both SPECs and of LOOPBACKHTTP_INTERFACE are regenerated.
- somsmkqsvxmpsyupsruszmunxpyynyty: LoopbackHTTP: refuse non-token header field names and match the Bearer scheme by scalar; public ContentLength parse and HTTPRequest.readOutcome (request, refused(400), closed); read returns nil for an invalid or differing repeated Content-Length
- sxktqtsyoppvvsostpovqryrkormoqlw: LoopbackHTTP: public HTTPRequest.parseHead for a request head already read, and public isFieldNameToken as the one RFC 9110 tchar rule; readOutcome parses its head with parseHead
- xuxryozrptmowsnvmwlmnqyzurrkwtqx: LoopbackHTTP: rename parseHead refusal vector labels to PH-X1..PH-X9
- xwrqppskpltxmsutnopzrzunkluuzxyl: LoopbackHTTP: typed head refusal reason (HTTPRequest.parseHeadThrowing, HTTPHeadRefusal) and a public bare CR/LF check for a complete or partial head (bareLineBreak(in:partial:)); parseHead and readOutcome answer as before; SPEC notes the moot-mgr Rust SSE route

## 3.0.1 -- 2026-12-09

- snlkqllwutsnxqrovrqyvzmpvurxrklt: land snlkqllwutsnxqrovrqyvzmpvurxrklt (zone/orc)

## 3.1.0 -- 2026-12-14

- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- zmvtvroqllkuqnzzwszxqrnxvlypzouy: land zmvtvroqllkuqnzzwszxqrnxvlypzouy (orc)
- ppvsnyqwpusyvqxnrnsytwyptvzwolzl: LoopbackHTTP: Rust port, crate loopback-http (packages/libs/LoopbackHTTP/rust), the Swift contract on std and extern C socket calls with no third-party crate; unit 72 and integration 13 (Darwin) / 6 (Linux) twins of the Swift suite plus raw-socket wire tests of SPEC 5 and 7; root workspace member and lock entry (approved, Orc #67231); INTERFACE Rust section and AGENTS.md both ports. Doc-Level: docs/reference/LOOPBACKHTTP_INTERFACE.md minor FIX-FORWARD: packages/libs/LoopbackHTTP/rust/src/socket/unix_listen_ops.rs:4-18 low: two public symbols (UnixListenOps, SystemUnixListenOps) in one file; split. FIX-FORWARD: packages/libs/LoopbackHTTP/rust/src/socket/posix_socket_listen_unix.rs low: three public fns in one impl (small-files). FIX-FORWARD: packages/libs/LoopbackHTTP/rust/src/socket/posix_socket_accept_one.rs low: three public fns in one impl (small-files). FIX-FORWARD: packages/libs/LoopbackHTTP/rust/Cargo.toml:6 low: rust-version 1.80 but tests/integration/wire/socket_pair.rs:27,56 use unsafe extern C (needs 1.82). FIX-FORWARD: packages/libs/LoopbackHTTP/rust/tests/wire/http_response_tests.rs:12-13 low: not_found test does not check Content-Type application/json (Swift twin too). FIX-FORWARD: packages/libs/LoopbackHTTP/rust/tests/wire/body_truncation_tests.rs:59 low: test name five_argument_init_defaults_content_length is false in Rust. FIX-FORWARD: packages/libs/LoopbackHTTP/rust/tests/integration/socket/listen_unix_tests.rs:1 low: borrows ZeroUmask and PROCESS_STATE from wire/socket_pair.rs; move to socket/support.rs. FIX-FORWARD: packages/libs/LoopbackHTTP/Tests/LoopbackHTTPTests/HeaderCapTests.swift:98-123 low: V1.5 checks elapsed time in the unit group. FIX-FORWARD: packages/libs/LoopbackHTTP/rust/tests/request/http_request_public_surface_tests.rs:60-66 and rust/tests/wire/request_parse_tests.rs:8-11 low: repeat RO-5 and RO-13/PH-X4 (fold candidates; Swift twins too).
- przyqymspsloulnvkrznmuuuwwpuoxyt: loopback-http: plain HTTP types build on every platform; only the socket code is Unix only (lh-plain-types-all-platforms, Orc #68926). Crate-wide cfg(unix) dropped; socket module and the wire read/send/SSE files gated; tests gated to match; INTERFACE Rust section updated. Unit 72/72 Rust, 73/73 Swift; cargo check --tests clean on Windows msvc/gnu and Linux. FIX-FORWARD: docs/reference/LOOPBACKHTTP_SPEC.md §8 (designer): add 'The socket code (POSIXSocket, SSEStream, and the socket reads and sends on HTTPRequest and HTTPResponse) is Unix only; the plain HTTP types build on every platform.' Draft sent to Orc-Moot #68993.
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major

## 3.1.1 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
