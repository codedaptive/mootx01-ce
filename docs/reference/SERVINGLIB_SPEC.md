---
title: ServingLib Specification
version: 3.2.2
status: active
date: 2026-12-28
description: Specifies ServingLib, the generic serving layer lifted out of AriaMcpKit (JSON-RPC and MCP framing, Host and Origin guards, the shedding gate and its liveness monitor, the stdio-to-HTTP bridge core, the signed first-party lane protocol under a host profile, and a conformance harness), in Swift and Rust.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SERVINGLIB_INTERFACE.md
  - docs/reference/LOOPBACKHTTP_SPEC.md
  - docs/reference/ARIA_MCP_SPEC.md
  - docs/reference/FIRST_PARTY_PROVIDER_SPEC.md
---

# ServingLib Specification

## § 1: What this package is

ServingLib is the serving layer a loopback MCP or JSON-RPC server needs, with no
estate, no tool and no product in it. AriaMcpKit and `aria-mcp-server` serve
through it; any other program can serve its own tools through it. It was lifted
out of AriaMcpKit (ADR 0038).

This package is a **Lib**: it holds wire rules and pure protocol code, and it
depends on no kit. It lives at `packages/libs/ServingLib`, with a Swift package
and a Rust crate (`serving-lib`), and ships in both ports.

## § 2: Scope

This specification defines what ServingLib does: the wire rules it enforces, the
profile a host passes it, what each port must match, and how it is proven.

It does not define:
- API names and signatures: SERVINGLIB_INTERFACE.md.
- Tools, tool routing, catalogs, the first-party provider's operations, recall
  policy or estate routes: they stay in AriaMcpKit (ARIA_MCP_SPEC,
  FIRST_PARTY_PROVIDER_SPEC).
- The socket, request parse and response writer: LoopbackHTTP (LOOPBACKHTTP_SPEC).
- ProductDock: it stays in the EE app (topology 1.2.0).

## § 3: Dependencies and layering

ServingLib depends on LoopbackHTTP and SubstrateKernel, and on nothing else in
the repository. Both ports take SHA-256, HMAC-SHA256 and HKDF-SHA256 from
SubstrateKernel (SUBSTRATEKERNEL_SPEC § 5.6 and § 5.10), the one home of those
functions, and write none of their own (ADR 0044). Swift also uses Foundation and
Synchronization. Rust also uses its LoopbackHTTP crate and `serde_json`, already
in the workspace. It takes no new third-party package or crate.

Nothing at the library layer below it depends on it. AriaMcpKit, `aria-mcp-server`
and `mootx01` depend on it, and so does every other package that names one of
its types (`JSONValue`, the JSON-RPC types, the gate's failure): each imports
ServingLib and declares the dependency itself, in both ports. No package
re-exports it, not as a whole module, not type by type, and not through a Rust
`pub use`, even where its types appear in that package's own public signatures:
the dependency shows in the build graph of the package that uses it
(GENIUSLOCUS_ENGINEERING_COOKBOOK § 20.4). It imports no product identity:
every name that belongs to mootx01 reaches it through the host profile (§ 5).

**Structure.** Every piece is logic over plain values and interfaces. It takes
the request LoopbackHTTP parsed, or a bridge frame, and returns what to send; no
piece opens a socket, reads the system clock, or touches standard input or
output. Time reaches the gate and its liveness monitor as a parameter or through
a clock interface. The bridge core and the harness reach the network, and the
bridge reaches its standard streams, through interfaces ServingLib declares. The
code that builds a server or a bridge joins LoopbackHTTP's listener and the real
implementations to them; ServingLib's tests use simple stand-ins.

The interfaces it declares:
- time: `ServingClock`, `ServingSleeper`;
- the network: `ServingFrameTransport`, which posts a frame and returns a `ServingHTTPReply`;
- the bridge's streams: `StdinFrameSource`, `StdoutFrameSink`, `StderrLineSink`;
- logging: `ServingLogger`;
- what the host serves: `JSONRPCHandler`, `ServingHostRoutes`, `ServingEventStreamSink`,
  `MCPInitializeFieldSupplier`, `MCPToolListSource`, `MCPToolCaller`;
- the harness's input: `ConformanceVectorFolder`.

## § 4: What it serves

Each piece below keeps the contract it has today. The cited section is the
contract, word for word, until the order that moves the code moves the text here;
behaviour does not change in the move.

1. **JSON-RPC 2.0 frames.** Requests, responses, error objects and codes, the
   UTF-8 gate, nesting-depth scan, and the number text: a double is written as C
   `%.17g` in every reply byte, in both ports (ARIA_MCP_SPEC § 6.1, second
   paragraph). A request that does not parse is answered `-32700` with a null
   id and a message that starts `Parse error: `; the text after that prefix is
   each port's own error text, so a test checks the code, the null id and the
   prefix (ARIA_MCP_INTERFACE, Body encoding and Nesting depth). The first-party
   lane answers its fixed `Parse error`. A number in an error object's `data`
   that a signed 64-bit integer cannot hold is written as a double, by the same
   `%.17g`, in both ports. A request is written with its keys in the order
   `jsonrpc`, `id`, `method`, `params`, and `id` and `params` are left out when
   absent (Swift `JSONRPCRequest.encoded()`, Rust `JSONRPCRequest::encoded`), so
   a consumer that sends a request never writes its own. Every JSON object that
   `JSONValue.encoded()` writes (Rust: the frames' encoder over
   `JsonValue::Object`, a `BTreeMap`) has its keys in UTF-8 byte order at every
   depth, in both ports; the reply envelope keys keep their fixed order:
   `jsonrpc`, `id`, then `result` or `error`, and an error object `code`,
   `message`, then `data`. Rust converts any
   `serde_json::Value` to the frames' value with no depth limit and no failure
   (`json_value_from_serde_total`): an integer a signed 64-bit integer holds
   stays an integer, and any other number becomes a double. The error encoder
   writes `data` through it.
2. **MCP framing.** `initialize` with protocol-version negotiation, the
   `tools/list` and `tools/call` envelopes, and the SSE stream's heartbeat: after
   the head, a `: heartbeat` comment every 15 s until the stream closes. The head
   bytes stay in LoopbackHTTP's SSE stream, which ServingLib reaches through
   `ServingEventStreamSink`. The host supplies the tool list and the call handler;
   ServingLib never sees a tool's meaning.
3. **Host and Origin guards.** The consumer's duty in LOOPBACKHTTP_SPEC § 6,
   rules 1-3, on every method, in this order. First, a present, non-loopback
   Host is refused 421, before anything else is read (rule 1: before routing or
   any SSE upgrade; `loopback_host_vectors.json`). Then a present, non-loopback
   Origin is refused 403, also on every method: that covers rule 2's SSE,
   sensitive reads and state-changing methods, and the host's read endpoints
   share it, as AriaMcpKit's guard does today (ARIA_MCP_SPEC § 12.1). Only then
   is the request routed, so a first-party path's 404 comes after both guards. A
   request with both a foreign Host and a foreign Origin gets 421.
4. **The shedding gate and its liveness monitor.** `maxConcurrent` admitted,
   `maxQueued` waiting, 503 when full; the monitor reports a stall once at the
   first shed at or after the bound, 900 s by default, closes it on an admission
   or a completion, and runs no timer or thread (ARIA_MCP_SPEC § 6.2, Gate
   liveness). The library never exits on a report: the host that installs the
   reporter owns the exit and its code.
5. **The stdio-to-HTTP bridge core.** One reply per request id, `-32603`
   synthesized on the four failure paths, no reply to a notification, 4 MiB per
   frame and buffer, at most 16 frames in flight with the seventeenth waiting
   (ARIA_MCP_SPEC § 6.4). A frame is everything up to its newline, less the
   carriage returns that end it (ARIA_MCP_INTERFACE § 2.4), and a frame left empty
   is skipped and not forwarded. When stdin ends, the bytes after the last newline
   are a frame by the same rules, forwarded as any other (ADR 0104). The 4 MiB cap counts the frame's bytes as read,
   its trailing carriage returns included, before they are stripped, so a line of
   4 MiB and a carriage return is over the cap. A frame over
   4 MiB is dropped whole, through its newline, and logged, with no reply: no
   part of it is forwarded. `mootx01 proxy` stays the command and calls this core.
   Four rules complete "one reply per request id":
   - A 202 is silent only for a notification. For a frame with an id it is read
     as any other 2xx status: an empty body is `-32603` `proxy: empty response
     (HTTP 202)`, and a body is relayed.
   - A reply's disposition is decided from its status and its body
     (`proxyDisposition(statusCode:body:isRequest:)` / `proxy_disposition`). No
     status line is `proxy: non-HTTP response`. An empty body, at any status, is
     `proxy: empty response (HTTP <status>)`. A 2xx body is relayed. A non-2xx
     body is relayed when the frame is a request and the body is a JSON-RPC
     response; any other non-2xx body, and any body with status 0, is
     `proxy: HTTP <status>` (ARIA_MCP_SPEC § 6.4). A body to be relayed, 2xx or
     not, must be exactly one JSON-RPC response object (no array, no second
     value) with no raw CR or LF, and its id must equal the request's id as a
     JSON value, type included (`1` is not `"1"`); it is written with one
     trailing LF. Any other body is `proxy: invalid response frame`. A daemon
     reply is a frame under the same 4 MiB cap: the transport stops reading at
     one byte over it, and the request gets `proxy: response too large`.
     Nothing is ever relayed for a notification, whatever the status or the
     body (ADR 0266). Status: not built in either port; the bridge relays the
     body as sent and compares no id.
   - The bridge reads a frame's id through the frames' UTF-8 gate and nesting
     scan (item 1). It cannot read a frame they refuse, a frame that is not
     JSON, a frame holding a number its reader cannot hold (such as `1e309`),
     or a frame whose top-level value is not an object (a number, a string, an
     array, `true`, `false` or `null`). Each of those is still
     forwarded, and an error the bridge synthesizes for it carries a null id
     (JSON-RPC 2.0 § 5). An object with no `id` member is a notification. An
     object with an `id` member of any value, `null` included, is a request
     and gets exactly one reply (JSON-RPC 2.0 § 4.1).
   - A synthesized error echoes the request's id: a string as it was, an integer
     as its digits, and an integer literal outside the signed 64-bit range as
     the request wrote it; any other number is written as item 1 writes a
     double, so `1.0` echoes as `1`. An id of `null`, `true`, `false`, an array
     or an object is written `null`.

   The core also holds the daemon wait the host runs before it starts the
   bridge (Swift `proxyWaitForDaemon`, Rust `proxy_wait_for_daemon`). It posts
   `{}` to the endpoint up to 240 times, 500 ms apart, and the daemon is up at
   the first post that completes and passes the responder check below. After the tenth
   failed post it logs `<product> proxy: daemon not up yet at <endpoint> —
   waiting (large estates take ~30 s to start)`. After the 240th it logs
   `<product> proxy: daemon not responding at <endpoint> after 2 min — is
   <product> running? (start with: <daemon start command>)` and reports the
   daemon not up. A sleep that fails ends the wait the same way, with no line.
   The product name and the start command come from the profile (§ 5).

   **Responder check (ADR 0266).** Nothing is forwarded until the responder at
   the endpoint proves it is the daemon. Every daemon the core can target
   (Swift and Rust `serve`, aria-mcp in both ports, the resident daemon), at
   each launch and before it accepts on a loopback listener, writes 32 bytes
   from the system random source to a token file for that endpoint. The file is
   readable only by the user (POSIX mode 0600 in a 0700 folder; on Windows an
   ACL that grants only the user), is written whole by rename, and is replaced
   at every launch. Its path is `<state folder>/loopback/<port>.token`: the
   host injects the product's per-user state folder through the token-read
   interface, and the profile names the file and the domain tag
   (`<product> loopback responder v1`; § 5). The daemon answers a challenge on a loopback-only
   route, never on the public lane: the proxy sends a fresh 32-byte nonce, and
   the daemon answers HMAC-SHA256 under the token over the domain tag followed
   by the nonce. The route reads no estate, is not a mutation, and is answered
   on a frozen serve. ServingLib owns the interface for the token read and the
   proof check (a Swift protocol, a Rust trait), a pure challenge-answer
   function, and the route path. Each host calls that function on its loopback
   listener before routing, so `routeServingRequest` / `route_serving_request`
   keeps its signature and the host decides which listener answers. The answer
   is compared in constant time, and a nonce is never reused.
   - A post that does not complete, or a token file that is not there yet,
     keeps the wait going.
   - A check that completes and fails makes the proxy read the token file
     again, with the same permission check. A changed token means a new daemon
     launched while the old one still held the port, so the wait goes on,
     inside its 240-try bound. The same token ends the wait at once with the
     daemon not up.
   - A token file another user can read ends the wait at once with the daemon
     not up.
   - Each end of the wait not up logs one line that names the endpoint and
     never the token or the answer.
   - After any transport failure the check runs again before the next frame is
     forwarded.
   - Ordinary HTTP clients of the daemon are not affected.
   Status: not built in either port or any daemon; the wait counts the daemon
   up at the first post the transport completes.
6. **The signed first-party lane protocol.** The descriptor, the HKDF key
   derivation, the proofs, the request and response MACs, the transcript, the
   strict-JSON reader, the replay window and the provider version vector and
   verdict, as AriaMcpKit's `AriaMCPWire` defines them today (ARIA_MCP_SPEC § 6.7
   and § 6.8; FIRST_PARTY_PROVIDER_SPEC § 2). The strict-JSON reader takes a
   field as an integer when it is an integer literal an unsigned 64-bit integer
   holds, or any other number whose 16-significant-digit decimal form, written
   without an exponent, is a whole number one holds; so `1000000000000000.5`
   reads as 10^15, and `1.5` and `1e16` are refused (Swift `exactUInt64`, Rust
   `exact_u64`; ADR 0159). Every name that is mootx01's comes
   from the profile (§ 5). The version vector comes as its type, its MAC, its
   encodability check and the verdict, with no values: ServingLib holds no
   release generation and no current vector, which are the host's (§ 5).
7. **A conformance harness.** It posts each case of a vector folder to a running
   server, compares the reply with the case's expected bytes or fields, and
   reports every case that differs, in both ports (§ 7).

## § 5: The host profile

The host passes one profile value (`ServingProfile`) when it builds a server, a
bridge or a first-party endpoint. It holds 29 names, all strings:
- the nine domain-separation strings of the first-party protocol: descriptor,
  session, auth, server proof, client proof, session key, established, request
  and response (mootx01's are `MOOTX01-AUTH-v1` and the eight beside it);
- the authorization scheme (mootx01's `Mootx01Session`) and the wire names of the
  sequence, request-MAC and response-MAC headers (mootx01's `Mootx01-Sequence`,
  `Mootx01-Request-MAC` and `Mootx01-Response-MAC`); ServingLib matches each
  header by its wire name lowered with ASCII case folding;
- the Keychain service and account under which the host keeps its secret, and
  the auth key identifier the descriptor carries (mootx01's
  `installation-root-v1`);
- the provider and service identifiers;
- the first-party endpoint and its request, challenge and establish paths;
- the method names of the first-party lane's three host methods: restrict recall
  to exportable, hosted estates, and open the manager setup window;
- the product name and the command that starts the daemon, which the bridge
  writes in its messages;
- the responder check's token file name and domain tag (§ 4 item 5;
  mootx01's tag is `mootx01 loopback responder v1`). Status: not built; the
  profile holds the 27 names above, and the six profile builders (three in
  AriaMcpKit, the rest in tests) gain these two in one batch with AriaMcpKit
  and mootx01 (ADR 0266).

The profile holds names only. It never holds a key, a secret or a signing root,
and ServingLib stores none. mootx01's profile is built in one place, in
AriaMcpKit, the lowest package both its users share; AriaMcpKit passes it, and
`mootx01 proxy` takes it from there. Every name MootProductIdentity already
spells (at least the provider, service and Keychain names) comes from
MootProductIdentity; every other name is the wire name as AriaMCPWire spells it
today (§ 4 item 6), since MootProductIdentity holds the names the product shows
on disk, in logs, to launchd, the Keychain and the operating system, not wire
names (MOOTPRODUCTIDENTITY_SPEC § 1). So every byte on the wire and every
shared vector stays as it is.

The values of the provider version vector a host publishes are the host's too,
and they are not in the profile, which holds names only. mootx01's vector is
`ProviderVersionVector.current`, declared in mootx01's `MootDaemonProvider` as an
extension of ServingLib's type: release generation 1, management revision 1 to
1, data-plane revision 2 to 2, estate schema 1 to 1, no migration target and no
capability revisions. Both provider shells, the command-line daemon and the
app's native helper, link `MootDaemonProvider`, so one value gives both
distribution forms the same generation. No Rust host publishes a provider
descriptor, so the Rust port carries no such value.

## § 6: Ports

Both ports carry every piece in § 4, with the same contract, outputs and errors.
The Rust first-party protocol is the Swift one, proven on the same vectors
(`first_party_provider_v1_vectors.json`). AriaMcpKit's Rust port still hosts no
first-party server (ARIA_MCP_SPEC § 13.2); the protocol being in ServingLib's
Rust half changes nothing in Aria's Rust behaviour.

## § 7: Vectors and the harness

ServingLib carries its own copies of the five shared vector files that test its
surface, in `packages/libs/ServingLib/Tests/Conformance`: AriaMcpKit's
`first_party_provider_v1_vectors.json`, `loopback_host_vectors.json` and
`mcp_number_tokens_v1.json`; LocusKit's `json_float_parse_v1.json`, for the
request parser's numbers; and `docs/reference/vectors/ARIA_MCP_FIRST_PARTY_AUTH_V1.json`,
for the first-party protocol's bytes. Four are byte for byte as their sources.
ServingLib's `loopback_host_vectors.json` is the source of the loopback Host
table: it holds every row of AriaMcpKit's copy and the refused hosts added
since, and a new Host row goes into it. Its tests read nothing outside the package
folder, which is published alone (§ 8). The 32 files in `AriaMcpKit/Tests/Conformance` stay where they are, unedited,
and AriaMcpKit's own tests keep reading them in both ports (§ 10). The harness
does not read them: a library cannot read a kit's test folder, and most of them
hold no request a server could answer (the composer and coaching fixtures, the
instant and value grammars).

The harness reads its own case format, `serving-conformance-v1`. A file in that
format has `format` set to that string and a `cases` array. Each case gives a
`name`, what the harness posts to the server, and an `expect` object with any of
`status`, `body` (the parsed reply), `bodyBytes` (the exact reply text) and
`fields` (dot paths into the reply, with their values). What it posts is exactly
one of `request`, a JSON-RPC value the harness encodes, or `requestBytes`, a
string whose UTF-8 bytes are posted as they are, so a case can send a frame that
does not parse and expect its `-32700`. A case with both keys, or neither, is
not in the format. `status` is an HTTP status from 100 to 599, written as any
JSON number with that integral value (`200`, `200.0` and `2e2` are the same
status, as § 4 item 6's reader takes an integer); any other value, `-1`
included, is not in the format. The
harness takes a server address and a vector folder, and returns the list of
cases that differ (empty when all match). Every file in the folder must be in
that format: the harness refuses a file that is not, naming it, and refuses a
folder that holds no case, so an empty or wrong folder never reads as a pass.

When AriaMcpKit serves through ServingLib, it runs the harness against its own
server in both ports, over a `serving-conformance-v1` folder of its own. The
folder covers the § 4 pieces its server takes from ServingLib that a posted
request reaches: the frames and number text, `initialize`, `tools/list` and
`tools/call`.

## § 8: Edition and licence

ServingLib is shared, published Apache-2.0 in the moot-system venue
(`scripts/lib_publish/venues.yml`). Its code comes only from shared paths, and
no signing root or key enters it (Backporter #66289); the Backporter checks both
at the leak review before the venue publish.

## § 9: Tests

Each piece's tests come with it from AriaMcpKit and `mootx01`, unchanged in what
they prove, with a twin in the other port where one is missing. Until a consumer
switches to ServingLib, it keeps its own copy of each piece and of its tests; the
order that switches it removes both. The five vector
files of § 7 run in both ports. The harness is proven against a server that answers one
case wrong: it reports that case and no other.

## § 10: Invariants

- No estate, tool or product code, and no product name outside the profile.
- Behaviour is unchanged by the move: the 32 Aria conformance files stay green
  in both ports with nothing edited.
- Every change lands whole and leaves `develop/1.1.x` releasable.

## § 11: Known gaps between this specification and the code

Both ports exist in `packages/libs/ServingLib`: the Swift module `ServingLib` and
the Rust crate `serving-lib`. AriaMcpKit, `aria-mcp-server`, `mootx01` and
Mootx01-App take every § 4 piece they use from them and keep no copy. No gap
between this specification and the code is open.
