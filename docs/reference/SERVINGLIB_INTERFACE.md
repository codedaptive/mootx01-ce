---
title: ServingLib Interface
version: 3.2.0
status: active
date: 2026-12-16
description: The public surface of ServingLib in Swift and Rust; the behaviour it carries is in SERVINGLIB_SPEC.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SERVINGLIB_SPEC.md
---

# ServingLib Interface

This is the public surface of ServingLib as built: the Swift module `ServingLib`
(its `public` declarations) and the Rust crate `serving-lib` (the `pub` items its
`lib.rs` re-exports). The behaviour behind each item is in SERVINGLIB_SPEC § 4.
`HTTPRequest` and `HTTPResponse` are LoopbackHTTP's types in both ports.

| Surface (SPEC § 4) | Swift (module `ServingLib`) | Rust (crate `serving-lib`) | Section |
|---|---|---|---|
| JSON-RPC frames | `JSONValue`, `JSONValueError`, `JSONUTF8Gate`, `JSONRawNestingScan`, `JSONRPCRequest`, `JSONRPCResponse`, `JSONRPCError`, `JSONRPCErrorCode`, `proxyIsJSONRPCResponse` | `JsonValue`, `JSONValueError`, `JSONParseError`, `JSONUTF8Gate`, `JSONRawNestingScan`, `JSONRPCRequest`, `JSONRPCResponse`, `ResponsePayload`, `JSONRPCError`, `JSONRPCErrorCode`, `proxy_is_jsonrpc_response`, wire-text functions | [JSON-RPC frames](#json-rpc-frames) |
| MCP framing | `mcpInitializeResult`, `mcpToolsListResult`, `mcpToolsCallResult`, `MCPProtocolVersions`, `MCPToolDescriptor`, `jsonRPCHTTPResponse`, `jsonRPCErrorHTTPResponse`, `driveSSEHeartbeat`, `routeServingRequest`, `preRoutingRefusal` | `initialize`, `tools_list`, `tools_call`, `SUPPORTED_PROTOCOL_VERSIONS`, `McpToolHost`, `json_rpc_http_response`, `drive_sse_stream`, `serve_sse`, `route_serving_request`, `pre_routing_refusal` | [MCP framing](#mcp-framing) |
| Host and Origin guards | `isLoopbackHost`, `isOriginAllowed`, `isFirstPartyTarget` | `is_loopback_host`, `is_origin_allowed`, `is_first_party_target`, `host_guard_response`, `origin_guard_response`, `trim_ows` | [Host and Origin guards](#host-and-origin-guards) |
| Shedding gate and liveness | `ConcurrencyGate`, `GateLivenessMonitor`, `GateLivenessFailure`, `shedResponse`, `capacityResponse` | `ConcurrencyGate`, `GateLivenessMonitor`, `GateLivenessFailure`, `shed_response`, `capacity_response` | [Shedding gate and liveness](#shedding-gate-and-liveness), [503 writers](#503-writers) |
| Bridge core | `ProxyBridge`, `ProxyConcurrencyGate`, `ProxyDisposition`, `proxyDisposition`, `proxyRequestID`, `proxyMaxFrameBytes`, `proxyWaitForDaemon` | `run_bridge`, `forward_frame`, `FrameGate`, `ProxyDisposition`, `proxy_disposition`, `proxy_request_id`, `proxy_wait_for_daemon`, `MAX_FRAME_BYTES`, `MAX_IN_FLIGHT_FRAMES` | [Bridge core](#bridge-core) |
| First-party protocol | `FirstPartyAuthProtocol`, `FirstPartyDescriptor`, `ReplayWindow`, `ProviderVersionVector`, `VersionCompatibilityVerdict`, `CanonicalEncoder` | `FirstPartyAuthProtocol`, `FirstPartyDescriptor`, `ReplayWindow`, `ProviderVersionVector`, `VersionCompatibilityVerdict`, `CanonicalEncoder` | [First-party protocol](#first-party-protocol) |
| Host profile | `ServingProfile` | `ServingProfile` | [Host profile](#host-profile) |
| Conformance harness | `ConformanceHarness`, `ConformanceCase`, `ConformanceReport`, `ConformanceDifference`, `ConformanceHarnessError`, `ConformanceVectorFolder` | `ConformanceHarness`, `ConformanceReport`, `CaseDifference`, `HarnessError`, `ConformanceVectorFolder` | [Conformance harness](#conformance-harness) |

The host supplies its side through these interfaces:

| Need | Swift protocol | Rust trait |
|---|---|---|
| Answer a JSON-RPC request | `JSONRPCHandler`: `func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse?` | `JSONRPCHandler: Send + Sync`: `fn handle(&self, request: &JSONRPCRequest) -> Option<JSONRPCResponse>` |
| The host's own GET and POST routes | `ServingHostRoutes`: `func get(_ request: HTTPRequest) async -> HTTPResponse?`, `func post(_ request: HTTPRequest) async -> HTTPResponse?` | `ServingHostRoutes: Send + Sync`: `fn get(&self, request: &HTTPRequest) -> Option<HTTPResponse>`, `fn post(&self, request: &HTTPRequest) -> Option<HTTPResponse>` |
| Log a line | `ServingLogger`: `func log(_ message: String)` | `Logger: Send + Sync`: `fn log(&self, line: &str)` |
| The tool list and call handler | `MCPToolListSource`, `MCPToolCaller`, `MCPInitializeFieldSupplier` | `McpToolHost` |
| The SSE stream and its ticks | `ServingEventStreamSink`, `ServingSleeper` | `SseSink`, `HeartbeatTimer` |
| The daemon wait's probe and sleep | `ServingFrameTransport`: `func post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply`; `ServingSleeper`: `func sleep(for duration: Duration) async throws` | two closures passed to `proxy_wait_for_daemon`: `probe: &mut dyn FnMut(&str, &[u8]) -> Result<FrameReply, String>` and `sleep: &mut dyn FnMut(Duration) -> Result<(), String>` |
| The clock of the liveness monitor | `ServingClock`: `func now() -> ContinuousClock.Instant` | a `now` closure, `Arc<dyn Fn() -> Instant + Send + Sync>` |
| The bridge's ends | `StdinFrameSource`, `StdoutFrameSink`, `StderrLineSink`, `ServingFrameTransport` | `FrameSource`, `FrameSink`, `FramePort`, `Logger` |
| A vector folder | `ConformanceVectorFolder` | `ConformanceVectorFolder` |

## JSON-RPC frames

| Item | Swift | Rust |
|---|---|---|
| JSON value | `enum JSONValue: Sendable, Equatable` with `null`, `bool(Bool)`, `integer(Int64)`, `double(Double)`, `string(String)`, `array([JSONValue])`, `object([String: JSONValue])` | `enum JsonValue` with `Null`, `Bool(bool)`, `Integer(i64)`, `Double(f64)`, `String(String)`, `Array(Vec<JsonValue>)`, `Object(BTreeMap<String, JsonValue>)` |
| Parse | `static func parse(_ data: Data) throws -> JSONValue` | `fn parse(bytes: &[u8]) -> Result<JsonValue, JSONParseError>` |
| Accessors | `objectValue`, `stringValue`, `integerValue: Int64?`, `boolValue`, `arrayValue` | `as_object`, `as_str`, `as_i64`, `as_bool`, `as_array`, `as_f64` |
| Nesting bound | `static let deepestAcceptedNesting = 127` | `const DEEPEST_ACCEPTED_NESTING: usize = 127` |
| Foundation and serde bridges | `static func from(_ any: Any) throws -> JSONValue`, `var foundationObject: Any`, `func encoded() throws -> Data` (object keys in UTF-8 byte order at every depth) | `impl TryFrom<serde_json::Value> for JsonValue`, `fn to_sj(v: JsonValue) -> serde_json::Value`, `fn json_value_from_serde_total(value: serde_json::Value) -> JsonValue` (no depth limit, never fails; a number that fits `i64` becomes `Integer`, any other `Double`) |
| Value errors | `enum JSONValueError: Error, Equatable`: `unsupportedType(String)`, `nestingTooDeep(deepestAccepted: Int)`, `notUTF8` | `enum JSONValueError`: `UnsupportedType(String)`, `NestingTooDeep { deepest_accepted: usize }`, `NotUtf8` |
| Parse errors | thrown from `parse` | `enum JSONParseError`: `Value(JSONValueError)`, `Syntax(String)` |
| UTF-8 gate | `JSONUTF8Gate.requireUTF8(in data: Data) throws` | `JSONUTF8Gate::require_utf8(bytes: &[u8]) -> Result<(), JSONValueError>` |
| Nesting scan | `JSONRawNestingScan.requireAcceptedNesting(in data: Data) throws` | `JSONRawNestingScan::require_accepted_nesting(bytes: &[u8]) -> Result<(), JSONValueError>` |
| Request | `struct JSONRPCRequest`: `jsonrpc`, `id: JSONValue?`, `method`, `params: JSONValue?`; `init(jsonrpc: String = "2.0", id:, method:, params:)`; `var isNotification: Bool`; `static func decode(_ value: JSONValue) -> JSONRPCRequest?`; `func encoded() throws -> Data` | `struct JSONRPCRequest`: `jsonrpc`, `id: Option<JsonValue>`, `method`, `params: Option<JsonValue>`; `fn is_notification(&self) -> bool`; `fn decode(value: &JsonValue) -> Option<JSONRPCRequest>`; `fn encoded(&self) -> Vec<u8>` |
| Response | `struct JSONRPCResponse`: `jsonrpc`, `id: JSONValue`, `payload: Payload` (`result(JSONValue)`, `error(JSONRPCError)`); `init(id:payload:)`; `static func ok(_ id:, _ result:)`; `static func failure(_ id:, _ error:)`; `func encoded() throws -> Data` | `struct JSONRPCResponse`: `id: JsonValue`, `payload: ResponsePayload` (`Result(JsonValue)`, `Error(JSONRPCError)`); `fn ok(id, result) -> Self`; `fn failure(id, error) -> Self`; `fn encoded(&self) -> Vec<u8>` |
| Response shape | `func proxyIsJSONRPCResponse(_ body: Data) -> Bool` | `fn proxy_is_jsonrpc_response(body: &[u8]) -> bool` |
| Error object | `struct JSONRPCError: Error`: `code: Int`, `message: String`, `data: JSONValue?`; `init(code:message:data: = nil)` | `struct JSONRPCError`: `code: i64`, `message: String`, `data: Option<serde_json::Value>`; `fn new(code: i64, message: impl Into<String>) -> Self` |
| Error codes | `JSONRPCErrorCode.parseError`, `invalidRequest`, `methodNotFound`, `invalidParams`, `internalError`, `toolDispatchFailure` | `JSONRPCErrorCode::PARSE_ERROR`, `INVALID_REQUEST`, `METHOD_NOT_FOUND`, `INVALID_PARAMS`, `INTERNAL_ERROR`, `TOOL_DISPATCH_FAILURE` |
| Wire text | inside `encoded()` | `fn wire_json_to_string(value: &serde_json::Value) -> String`, `fn swift_serialization_double(value: f64) -> String` |

The error codes are -32700, -32600, -32601, -32602, -32603 and -32010.

`JSONRPCRequest.encoded` writes the keys in the order `jsonrpc`, `id`, `method`,
`params`, and leaves out `id` and `params` when they are absent.

`proxyIsJSONRPCResponse` and `proxy_is_jsonrpc_response` return true when the body
parses as a JSON object with `jsonrpc` "2.0", an `id`, and exactly one of `result`
or `error`.

## MCP framing

| Item | Swift | Rust |
|---|---|---|
| `initialize` | `func mcpInitializeResult(params: JSONValue?, serverName: String, serverVersion: String, fields: any MCPInitializeFieldSupplier) -> JSONValue` | `fn initialize(host: &dyn McpToolHost, params: Option<&JsonValue>) -> JsonValue` |
| `tools/list` | `func mcpToolsListResult(source: any MCPToolListSource) async -> JSONValue` | `fn tools_list(host: &dyn McpToolHost) -> JsonValue` |
| `tools/call` | `func mcpToolsCallResult(params: JSONValue?, caller: any MCPToolCaller) async throws -> JSONValue` | `fn tools_call(host: &dyn McpToolHost, params: Option<&JsonValue>) -> Result<JsonValue, JSONRPCError>` |
| Protocol versions | `MCPProtocolVersions.supportedProtocolVersions: [String]`, `latestSupportedProtocolVersion: String`, `negotiate(requested: String?) -> String` | `const SUPPORTED_PROTOCOL_VERSIONS: &[&str]` |
| A tool | `struct MCPToolDescriptor`: `name`, `description`, `inputSchema`, `outputSchema: JSONValue?`, `annotations: JSONValue?` | a `JsonValue` from `McpToolHost::tools` |
| Host side | `MCPToolListSource.toolDescriptors() async -> [MCPToolDescriptor]`; `MCPToolCaller.callTool(name: String, arguments: JSONValue, params: [String: JSONValue]) async throws -> JSONValue`; `MCPInitializeFieldSupplier.serverInfoFields()`, `capabilityFields()`, each `-> [String: JSONValue]` | `McpToolHost`: `server_name(&self) -> &str`, `server_version(&self) -> &str`, `extra_server_info` and `extra_capabilities` (each `-> BTreeMap<String, JsonValue>`, empty by default), `tools(&self) -> Vec<JsonValue>`, `call(&self, name: &str, arguments: JsonValue, params: &BTreeMap<String, JsonValue>) -> Result<JsonValue, JSONRPCError>` |
| JSON-RPC reply | `func jsonRPCHTTPResponse(_ response: JSONRPCResponse, logger: any ServingLogger) -> HTTPResponse`; `func jsonRPCErrorHTTPResponse(_ id: JSONValue, code: Int, message: String) -> HTTPResponse` | `fn json_rpc_http_response(response: Option<&JSONRPCResponse>) -> HTTPResponse` |
| Request routing | `func routeServingRequest(_ request: HTTPRequest, profile: ServingProfile, handler: any JSONRPCHandler, hostRoutes: any ServingHostRoutes, logger: any ServingLogger) async -> HTTPResponse` | `fn route_serving_request(request: &HTTPRequest, profile: &ServingProfile, handler: &dyn JSONRPCHandler, host_routes: &dyn ServingHostRoutes) -> HTTPResponse` |
| SSE heartbeat | `func driveSSEHeartbeat(sink: any ServingEventStreamSink, sleeper: any ServingSleeper, interval: Duration = .seconds(15)) async` | `fn drive_sse_stream(sink: &mut dyn SseSink, timer: &mut dyn HeartbeatTimer)`; `const SSE_HEARTBEAT_INTERVAL_MS: u64 = 15_000` |
| SSE with its gate | in the host | `fn serve_sse(req: &HTTPRequest, sse_gate: &Arc<ConcurrencyGate>, sink: &mut dyn SseSink, timer: &mut dyn HeartbeatTimer) -> Option<HTTPResponse>` |
| SSE sink | `ServingEventStreamSink`: `writeHead() -> Bool`, `writeRaw(_ bytes: Data) -> Bool`; `ServingSleeper`: `sleep(for duration: Duration) async throws` | `SseSink`: `write_head(&mut self) -> bool`, `send_comment(&mut self, text: &str) -> bool`; `HeartbeatTimer`: `wait_tick(&mut self) -> bool` |

## Host and Origin guards

| Item | Swift | Rust |
|---|---|---|
| Loopback Host | `func isLoopbackHost(_ host: String?) -> Bool` | `fn is_loopback_host(host: Option<&str>) -> bool` |
| Allowed Origin | `func isOriginAllowed(_ origin: String?) -> Bool` | `fn is_origin_allowed(origin: Option<&str>) -> bool` |
| First-party path | `func isFirstPartyTarget(_ target: String, profile: ServingProfile) -> Bool` | `fn is_first_party_target(target: &str, profile: &ServingProfile) -> bool` |
| Guard replies | `func preRoutingRefusal(_ request: HTTPRequest, profile: ServingProfile) -> HTTPResponse?` | `fn pre_routing_refusal(request: &HTTPRequest, profile: &ServingProfile) -> Option<HTTPResponse>`; `fn host_guard_response(req: &HTTPRequest) -> Option<HTTPResponse>` (421), `fn origin_guard_response(req: &HTTPRequest) -> Option<HTTPResponse>` (403) |
`preRoutingRefusal` and `pre_routing_refusal` return 421 for a Host that is not
loopback, then 403 for an Origin that is not allowed, then 404 for a first-party
path, and otherwise no response.

| Header trim | LoopbackHTTP's `HTTPRequest.headerOWS` | `fn trim_ows(s: &str) -> &str` |

## Shedding gate and liveness

| Item | Swift | Rust |
|---|---|---|
| Gate | `final class ConcurrencyGate: @unchecked Sendable`; `init(maxConcurrent: Int = 64, maxQueued: Int = 256)`; `maxConcurrent`, `maxQueued` | `struct ConcurrencyGate`; `fn new(max_concurrent: usize, max_queued: usize) -> Arc<Self>`; `max_concurrent`, `max_queued` |
| Admission | `tryEnqueue() -> Bool`, `waitForSlot() async`, `tryAcquire() async -> Bool`, `release()`, `currentDepth: Int` | `try_enqueue(self: &Arc<Self>) -> bool`, `wait_for_slot(&self)`, `try_acquire(self: &Arc<Self>) -> bool`, `release(&self)`, `current_depth(&self) -> usize` |
| Monitor install | `installLivenessMonitor(_ monitor: GateLivenessMonitor) -> Bool`, `var installedLivenessMonitor: GateLivenessMonitor? { get }` | `install_liveness_monitor(&self, monitor: Arc<GateLivenessMonitor>) -> bool`, `liveness_monitor(&self) -> Option<&Arc<GateLivenessMonitor>>` |
| Monitor | `final class GateLivenessMonitor: Sendable`; `static let defaultBound: Duration = .seconds(900)`; `init(bound: Duration = defaultBound, clock: any ServingClock, report: @escaping @Sendable (GateLivenessFailure) -> Void)`; `bound: Duration` | `struct GateLivenessMonitor`; `const DEFAULT_BOUND: Duration` (900 s); `fn new(bound: Duration, now: Arc<dyn Fn() -> Instant + Send + Sync>, report: Arc<dyn Fn(GateLivenessFailure) + Send + Sync>) -> Arc<Self>`; `fn bound(&self) -> Duration` |
| Monitor events | `gateShed(maxConcurrent: Int, maxQueued: Int)`, `gateAdmitted()`, `requestCompleted()` | `gate_shed(&self, max_concurrent: usize, max_queued: usize)`, `gate_admitted(&self)`, `request_completed(&self)` |
| Stall report | `struct GateLivenessFailure: Error`: `bound`, `stalledFor`, `maxConcurrent`, `maxQueued`; `init(bound:stalledFor:maxConcurrent:maxQueued:)` | `struct GateLivenessFailure` (`Display`, `Error`): `bound`, `stalled_for`, `max_concurrent`, `max_queued` |

### 503 writers

`shedResponse` is sent when the concurrency gate is full; `capacityResponse` when
the SSE gate is full.

| Writer (Swift / Rust) | Status | Headers | Body |
|---|---|---|---|
| `shedResponse() -> HTTPResponse` / `shed_response() -> HTTPResponse` | 503 | `Content-Type: application/json`, `Retry-After: 1` | `{"error":"service_unavailable","retry_after":1}` |
| `capacityResponse() -> HTTPResponse` / `capacity_response() -> HTTPResponse` | 503 | `Content-Type: application/json`, `Retry-After: 5` | `{"error":"sse_capacity_exceeded"}` |

## Bridge core

Which frames get a reply, and the id a synthesized error carries (a null id
included), are SPEC § 4 item 5. In both ports a freed in-flight slot goes to the
oldest waiter (FIFO hand-off).

| Item | Swift | Rust |
|---|---|---|
| Run the bridge | `struct ProxyBridge: Sendable`; `init(endpoint: URL, transport: any ServingFrameTransport, input: any StdinFrameSource, output: any StdoutFrameSink, log: any StderrLineSink, profile: ServingProfile, maxConcurrent: Int = 16)`; `func run() async` | `fn run_bridge(source: &mut dyn FrameSource, port: Arc<dyn FramePort>, sink: Arc<dyn FrameSink>, logger: &dyn Logger, profile: &ServingProfile) -> BridgeEnd`; `enum BridgeEnd`: `EndOfInput`, `ReadError(String)` |
| Forward one frame | `func forward(_ frame: Data) async` on `ProxyBridge` | `fn forward_frame(port: &dyn FramePort, frame: &[u8], sink: &dyn FrameSink)` |
| In-flight gate | `actor ProxyConcurrencyGate`: `init(maxConcurrent: Int)`, `acquire() async`, `release()`, `currentInFlight: Int` | `struct FrameGate`: `fn new(max_in_flight: usize) -> Arc<FrameGate>`, `acquire(&self)`, `release(&self)`, `in_flight(&self) -> usize`; `const MAX_IN_FLIGHT_FRAMES: usize = 16` |
| Frame size | `let proxyMaxFrameBytes: Int = 4 * 1024 * 1024` | `const MAX_FRAME_BYTES: usize = 4 * 1024 * 1024` |
| Reply disposition | `enum ProxyDisposition`: `silent`, `relay`, `error(String)`; `func proxyDisposition(statusCode: Int?, body: Data, isRequest: Bool) -> ProxyDisposition` | `enum ProxyDisposition`: `Silent`, `Relay`, `Error(String)`; `fn proxy_disposition(status: Option<u16>, body: &[u8], is_request: bool) -> ProxyDisposition` |
| Request id | `func proxyRequestID(of frame: Data) -> String?` | `fn proxy_request_id(frame: &[u8]) -> Option<String>` |
| Error frame | inside `ProxyBridge` | inside `forward_frame` |
| Wait for the daemon | `func proxyWaitForDaemon(endpoint: URL, transport: any ServingFrameTransport, sleeper: any ServingSleeper, log: any StderrLineSink, profile: ServingProfile) async -> Bool` | `fn proxy_wait_for_daemon(endpoint: &str, probe: &mut dyn FnMut(&str, &[u8]) -> Result<FrameReply, String>, sleep: &mut dyn FnMut(Duration) -> Result<(), String>, logger: &dyn Logger, profile: &ServingProfile) -> bool` |
| Input | `StdinFrameSource.nextChunk() async -> Data` | `FrameSource.next_frame(&mut self) -> std::io::Result<FrameRead>`; `enum FrameRead`: `Frame(Vec<u8>)`, `Oversized`, `End`; `struct LineFrameSource<R: Read>`: `fn new(reader: R) -> Self` |
| Output and log | `StdoutFrameSink.write(_ bytes: Data) async`; `StderrLineSink.writeLine(_ line: String)` | `FrameSink.write_frame(&self, frame: &[u8])`; `Logger.log(&self, line: &str)` |
| HTTP post | `ServingFrameTransport.post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply`; `struct ServingHTTPReply`: `status: Int?`, `body: Data` | `FramePort.post_frame(&self, frame: &[u8]) -> Result<FrameReply, String>`; `struct FrameReply`: `status: Option<u16>`, `body: Vec<u8>` |

A reply to a request with a non-2xx status is relayed when its body is a JSON-RPC 2.0
response (`proxyIsJSONRPCResponse` / `proxy_is_jsonrpc_response`, under JSON-RPC
frames). Otherwise the
bridge answers `proxy: HTTP <status>`, or `proxy: empty response (HTTP <status>)`
for an empty body. Status 0 and notifications are never relayed on a failure path.

## First-party protocol

`FirstPartyAuthProtocol` is a namespace: a case-less `enum` in Swift, a unit
`struct` in Rust. Every function that names a domain or header takes the profile.

| Item | Swift (`static` on `FirstPartyAuthProtocol`) | Rust (associated on `FirstPartyAuthProtocol`) |
|---|---|---|
| Wire identity | `authorizationHeader`, `contentType`, `requestMethod`, `authProtocolIdentifier`, `descriptorSchemaVersion`, `contractRevision`, `mcpProtocolVersion`, `rootKeyByteCount` | `AUTHORIZATION_HEADER`, `CONTENT_TYPE`, `REQUEST_METHOD`, `AUTH_PROTOCOL_IDENTIFIER`, `DESCRIPTOR_SCHEMA_VERSION`, `CONTRACT_REVISION`, `MCP_PROTOCOL_VERSION`, `ROOT_KEY_BYTE_COUNT` |
| Limits | `nonceByteCount`, `sessionIdentifierByteCount`, `macByteCount`, `maxChallenges`, `challengeLifetime`, `maxSessions`, `sessionIdleTimeout`, `sessionAbsoluteTimeout`, `replayWindowWidth`, `handshakeMaxBodyBytes` | `NONCE_BYTE_COUNT`, `SESSION_IDENTIFIER_BYTE_COUNT`, `MAC_BYTE_COUNT`, `MAX_CHALLENGES`, `CHALLENGE_LIFETIME`, `MAX_SESSIONS`, `SESSION_IDLE_TIMEOUT`, `SESSION_ABSOLUTE_TIMEOUT`, `REPLAY_WINDOW_WIDTH`, `HANDSHAKE_MAX_BODY_BYTES` |
| Content type | `isExactContentType(_ raw: String) -> Bool` | `is_exact_content_type(raw: &str) -> bool` |
| Key derivation | `descriptorKey(installationRoot:profile:)`, `authKey(installationRoot:descriptorDigest:profile:)`, `sessionKey(installationRoot:transcript:profile:)`, each `-> [UInt8]` | `descriptor_key(installation_root, profile)`, `auth_key(installation_root, descriptor_digest, profile)`, `session_key(installation_root, transcript, profile)`, each `-> Vec<u8>` |
| Proofs | `serverProof(authKey:transcript:profile:)`, `clientProof(authKey:transcript:profile:)`, `establishmentProof(sessionKey:transcript:profile:)`, each `-> [UInt8]` | `server_proof(auth_key, transcript, profile)`, `client_proof(auth_key, transcript, profile)`, `establishment_proof(session_key, transcript, profile)`, each `-> Vec<u8>` |
| MACs | `requestMAC(sessionKey:sessionIdentifier:sequence:method:path:contentType:body:profile:) -> [UInt8]`; `responseMAC(sessionKey:sessionIdentifier:sequence:status: UInt16, contentType:body:profile:) -> [UInt8]` | `request_mac(session_key, session_identifier, sequence: u64, method, path, content_type, body, profile) -> Vec<u8>`; `response_mac(session_key, session_identifier, sequence: u64, status: u16, content_type, body, profile) -> Vec<u8>` |
| Transcript | `sessionTranscript(descriptorDigest:providerIdentifier:serviceIdentifier:endpoint:instanceIdentifier: UUID, estateIdentifier: UUID, binaryVersion:descriptorSchemaVersion:contractRevision:mcpProtocolVersion:credentialGeneration:descriptorGeneration:clientNonce:serverNonce:sessionIdentifier:issuedAt:idleExpiry:absoluteExpiry:profile:) -> [UInt8]` | `session_transcript(` the same nineteen arguments, identifiers as `[u8; 16]` `) -> Vec<u8>` |
| Strict JSON | `strictJSONObject(_ data: Data, expected: Set<String>, maxBytes: Int = handshakeMaxBodyBytes) -> [String: Any]?`; `topLevelJSONKeys(_ data: Data) -> [String]?`; `exactUInt64(_ value: Any?) -> UInt64?` | `strict_json_object(data: &[u8], expected: &BTreeSet<&str>, max_bytes: usize) -> Option<Map<String, Value>>`; `top_level_json_keys(data: &[u8]) -> Option<Vec<String>>`; `exact_u64(value: Option<&Value>) -> Option<u64>` |
| Wire encodings | `base64URLEncode(_ bytes: [UInt8]) -> String`, `base64URLDecode(_ string: String) -> [UInt8]?`, `parseSequenceHeader(_ raw: String) -> UInt64?`, `formatSequenceHeader(_ sequence: UInt64) -> String` | `base64url_encode(bytes: &[u8]) -> String`, `base64url_decode(string: &str) -> Option<Vec<u8>>`, `parse_sequence_header(raw: &str) -> Option<u64>`, `format_sequence_header(sequence: u64) -> String` |
| Constant-time compare | `constantTimeEquals(_ lhs: [UInt8], _ rhs: [UInt8]) -> Bool` | `constant_time_equals(lhs: &[u8], rhs: &[u8]) -> bool` |

| Type | Swift | Rust |
|---|---|---|
| `FirstPartyDescriptor` | `struct`, sixteen fields from `schemaVersion: Int` to `descriptorMAC: [UInt8]`, identifiers `UUID`; memberwise `init`; `macInput(profile:)`, `canonicalBytes(profile:)`, `digest(profile:)` (each `-> [UInt8]`), `hasEncodableFieldWidths: Bool`, `verifyMAC(installationRoot:profile:) -> Bool` | `struct`, the same sixteen fields, `schema_version: i64` to `descriptor_mac: Vec<u8>`, identifiers `[u8; 16]`; `mac_input`, `canonical_bytes`, `digest` (each `(&self, profile: &ServingProfile) -> Vec<u8>`), `has_encodable_field_widths(&self) -> bool`, `verify_mac(&self, installation_root: &[u8], profile: &ServingProfile) -> bool` |
| `ProviderVersionVector` | `struct`: `providerReleaseGeneration`, `managementRevisionMinimum`, `managementRevisionMaximum`, `dataPlaneRevisionMinimum`, `dataPlaneRevisionMaximum`, `estateSchemaMinimum`, `estateSchemaMaximum` (each `UInt64`), `migrationTargetSchema: UInt64?`, `capabilityRevisions: [String: UInt64]`; memberwise `init`; `hasEncodableFieldWidths: Bool`; `appendWire1Fields(_ encoder: inout CanonicalEncoder)`; `static schema3MAC(descriptor:vector:installationRoot:profile:) -> [UInt8]`; `static verifySchema3MAC(descriptor:vector:installationRoot:profile:) -> Bool` | `struct`: the same fields as `u64`, `migration_target_schema: Option<u64>`, `capability_revisions: BTreeMap<String, u64>`; `has_encodable_field_widths(&self) -> bool`; `append_wire1_fields(&self, encoder: &mut CanonicalEncoder)`; `schema3_mac(descriptor: &FirstPartyDescriptor, vector: &Self, installation_root: &[u8], profile: &ServingProfile) -> Vec<u8>`; `verify_schema3_mac(` the same `) -> bool` |
| `VersionCompatibilityVerdict` | `enum: String, CaseIterable`: `compatible`, `generationDowngrade`, `keepOwnerNoOverlap`, `candidateCannotReadEstate`, `legacyNotEligibleForAutomatedTakeover`, `updateApp`, `updateCliService`, `updateCliClient`, `repairOwnership` | `enum`: the same nine cases in UpperCamelCase; `const ALL_CASES: [Self; 9]`; `fn raw_value(self) -> &'static str` (the Swift raw values); `fn from_raw_value(raw: &str) -> Option<Self>` |
| `ReplayWindow` | `struct`: `init()`, `highestSeen: UInt64`, `bitmap: UInt128`, `isExhausted: Bool`, `mutating func admit(_ sequence: UInt64) -> Bool` | `struct`: `fn new() -> Self`, `highest_seen(&self) -> u64`, `bitmap(&self) -> u128`, `is_exhausted(&self) -> bool`, `admit(&mut self, sequence: u64) -> bool` |
| `CanonicalEncoder` | `struct`: `init()`, `bytes: [UInt8]`, `appendString`, `appendBytes`, `appendUInt64`, `appendUInt32`, `appendUInt16`, `appendUUID(_ value: UUID)`, `appendCapabilities(_ values: [String])`, `appendSortedMap(_ map: [String: UInt64])` | `struct`: `fn new() -> Self`, `bytes(&self) -> &[u8]`, `into_bytes(self) -> Vec<u8>`, `append_string`, `append_bytes`, `append_u64`, `append_u32`, `append_u16`, `append_uuid(value: [u8; 16])`, `append_capabilities(values: &[String])`, `append_sorted_map(map: &BTreeMap<String, u64>)` |

`ProviderVersionVector` is the type with no values: ServingLib declares no current
vector in either port (SPEC § 4 item 6, § 5).

## Host profile

`ServingProfile` holds the 27 names of SPEC § 5, all strings, in both ports:
`struct ServingProfile: Sendable, Equatable` with a memberwise `init` in Swift, a
`struct` with `pub` fields in Rust.

| Group | Swift fields | Rust fields |
|---|---|---|
| Domains | `descriptorDomain`, `sessionDomain`, `authDomain`, `serverProofDomain`, `clientProofDomain`, `sessionKeyDomain`, `establishedDomain`, `requestDomain`, `responseDomain` | `descriptor_domain`, `session_domain`, `auth_domain`, `server_proof_domain`, `client_proof_domain`, `session_key_domain`, `established_domain`, `request_domain`, `response_domain` |
| Scheme and headers | `authorizationScheme`, `sequenceHeaderWireName`, `requestMACHeaderWireName`, `responseMACHeaderWireName` | `authorization_scheme`, `sequence_header_wire_name`, `request_mac_header_wire_name`, `response_mac_header_wire_name` |
| Keychain and key | `keychainService`, `keychainAccount`, `authKeyIdentifier` | `keychain_service`, `keychain_account`, `auth_key_identifier` |
| Identifiers and paths | `providerIdentifier`, `serviceIdentifier`, `endpoint`, `requestPath`, `challengePath`, `establishPath` | `provider_identifier`, `service_identifier`, `endpoint`, `request_path`, `challenge_path`, `establish_path` |
| Host methods | `restrictRecallToExportableMethod`, `hostedEstatesMethod`, `openManagerSetupWindowMethod` | `restrict_recall_to_exportable_method`, `hosted_estates_method`, `open_manager_setup_window_method` |
| Product | `productName`, `daemonStartCommand` | `product_name`, `daemon_start_command` |
| Matched header names (ASCII-lowered wire names) | `sequenceHeader`, `requestMACHeader`, `responseMACHeader` (computed `String`) | `sequence_header(&self)`, `request_mac_header(&self)`, `response_mac_header(&self)` (each `-> String`) |

`ARIAServerConstants` is AriaMcpKit's: it names Aria's own server. AriaMcpKit
builds mootx01's `ServingProfile` from MootProductIdentity.

## Conformance harness

| Item | Swift | Rust |
|---|---|---|
| Harness | `struct ConformanceHarness: Sendable`; `init(endpoint: URL, transport: any ServingFrameTransport)`; `func run(folder: any ConformanceVectorFolder) async throws -> ConformanceReport` | `struct ConformanceHarness`; `fn run_folder(port: &dyn FramePort, folder: &dyn ConformanceVectorFolder) -> Result<ConformanceReport, HarnessError>` |
| Folder | `ConformanceVectorFolder.vectorFiles() throws -> [String: Data]` | `ConformanceVectorFolder: Send + Sync`: `fn vector_files(&self) -> Result<BTreeMap<String, Vec<u8>>, HarnessError>` |
| Case | `struct ConformanceCase`: `static let format = "serving-conformance-v1"`; `file`, `name`, `request: ConformanceRequest`, `expectedStatus: Int?`, `expectedBody: JSONValue?`, `expectedBodyBytes: String?`, `expectedFields: [String: JSONValue]`; `init`; `static func decode(file: String, data: Data) throws -> [ConformanceCase]` | not public |
| Case request | `enum ConformanceRequest: Sendable, Equatable`: `json(JSONValue)`, `bytes(String)`; `func frame() throws -> Data` | not public |
| Report | `struct ConformanceReport`: `casesRun: Int`, `differing: [ConformanceDifference]`; `init(casesRun:differing:)` | `struct ConformanceReport`: `cases_run: usize`, `differing: Vec<CaseDifference>` |
| A differing case | `struct ConformanceDifference`: `file`, `name`, `expected`, `actual` (each `String`); `init(file:name:expected:actual:)` | `struct CaseDifference`: `file`, `case`, `detail` (each `String`) |
| Errors | `enum ConformanceHarnessError: Error`: `invalidCaseFile(file: String, reason: String)`, `noCases` | `enum HarnessError`: `Io { path, message }`, `InvalidCaseFile { file, reason }`, `NoCases` |

A case has exactly one of `request` (a JSON value) or `requestBytes` (a string sent
as its UTF-8 bytes) in both ports. The expected status (`expect.status`, Swift
`expectedStatus`) is an integral HTTP status from
100 to 599 (`200`, `200.0` and `2e2` are the same); a case file with any other
status is refused.
