# SERVINGLIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## 3.0.0 -- 2026-12-14

- zyzkputvzxkynrwwzossvnmnqtkzuvqr: land zyzkputvzxkynrwwzossvnmnqtkzuvqr (orc)
- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- mwprrzxmrvkyvtumvnvvvompkywzwmwu: orc: specs for M4 and M5. ADR 0043 and FACTEXTRACTIONKIT_SPEC/INTERFACE let Rust run cross-encoder-judge-v2 on onnx (split-plane f16 inputs, logits output, support_index), v1 int64/p_true stays; ADR 0042 tense fixed (candle standalone selector stays until the ONNX loader lands); ADR 0044 and SUBSTRATEKERNEL_SPEC 5.10 byte-salt HKDF-SHA256; SERVINGLIB_SPEC 3, 4, 9, 11
- zspzopssrsxlyoonpkvovzxmpxktlpzl: land zspzopssrsxlyoonpkvovzxmpxktlpzl (orc)
- spkuxrstowuwpzqkxuwqwwysktqnlqto: land spkuxrstowuwpzqkxuwqwwysktqnlqto (ServingLib)
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major
- vnunvwukzupsvmlzkxotsvlmywpsktyu: ServingLib fix-forwards and AriaMcpKit wire parity: sl-ff-bridge (control-char escaping, oversized frame dropped whole, 202 reply per request id, id read through the strict reader, shared FIFO slots), sl-ff-harness (refuses other-format files and empty folders, reports cases run, Rust folder trait), sl-ff-frames (tools/call passes params, exact_u64 parity, vectors in Tests/Conformance, public UTF-8 gate and nesting scan, parity riders), sl-amk-parity items 1-2 (reply members in jsonrpc, id, result/error order; error data as a JSON value).
- qopyynqxkyzylrzkrrplsktnxosyqosx: ServingLib: Swift shedResponse and capacityResponse, the 503 writers, give the same bytes as Rust shed_response and capacity_response (503, application/json, Retry-After 1 / 5, the same bodies); Rust capacity_response is public in sse/capacity_response.rs; loopback_host_vectors.json gains six refused hosts (six-digit port, double port, subdomain, long s, fullwidth port, leading LF), both ports agree; SERVINGLIB_INTERFACE lists the writers.
- xvnwlqqowummktyqpsvrspmluouvmusz: orc: specs after serve-through. ADR 0048: no package re-exports ServingLib's types; ARIA_MCP_INTERFACE 2.2, 2.3, 13.4, 14.1, 14.2.1, 14.5, 15.1, 15.2 and MOOTINTENTKIT_SPEC 3 name ServingLib as the home of the moved types. ADR 0049: ServingLib keeps the ProviderVersionVector type and the host owns its values (SERVINGLIB_SPEC 4 item 6, 5). ADR 0050: ServingLib's loopback_host_vectors.json is the source of the Host table (7). FACTEXTRACTIONKIT_SPEC: the finder package span_budget range is 1...2046, and the Rust v2 judge runs J-v24 fp16 on onnx with its export receipt.
- tqnulwuqnxyqxqzuqtmsqtksmqnxtwno: ServingLib: ProviderVersionVector is the type only (ADR 0049, Designer-Moot #70353). Swift releaseGeneration and current, Rust RELEASE_GENERATION and current() removed; which generation and revisions a provider publishes is the host's value. Tests build their own vector with the same values; Rust provider_version_vector_current deleted with its code.
- qwxnprtowwqtrqskmxsttnttnvwnqztw: orc: SERVINGLIB_SPEC 4 item 5 (ADR 0051): an id member of any value makes a frame a request with one reply; a refused, non-JSON or non-object frame is forwarded with a null-id synthesized error; a null, bool, array or object id is written null. 11 keeps one open gap, the bridge's notification reading of those frames. Doc-Level: minor
- olyquvwqxulsxkyyprprozyonwvsrwlz: ServingLib M5 follow-up (Orc #70609, #70629, #70634, #70648): sl-ff-spec-gaps, sl-docs-m5, sl-rm-proxy-error-frame.
- lstowzvtpyktwxxkmksnvvzmotwutxxn: land lstowzvtpyktwxxkmksnvvzmotwutxxn (orc)
- xpllvmsxluszzmxrrrlqxzkyokpwuppx: orc: SERVINGLIB_SPEC 4 item 5 states the bridge core's daemon wait as both ports build it: up to 240 posts of {} 500 ms apart, the waiting line after the tenth, the give-up line naming the profile's daemon start command, a failed sleep ending the wait silently. Doc-Level: minor
- yzukoszlrpskotsrxmkuwvtzxusqyswy: land yzukoszlrpskotsrxmkuwvtzxusqyswy (ServingLib)
- usmwwyvzzzwqvrxuykzuvwyyqrotoszu: squash zone/orc
- mrotknynmlqppoqwkykmmytqnslrkrqk: squash zone/orc
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)
- nvzyzzpstuvumtpopspvlstxvsnktkmm: land nvzyzzpstuvumtpopspvlstxvsnktkmm (ServingLib)

## 3.0.1 -- 2026-12-15

- tqnsltstsltyykvqsnxvwoowsrrnzvzo: ServingLib fix-forward batch 2: test twins, test structure, Frames move of the response-shape check.

## 3.1.0 -- 2026-12-15

- lxlmnywsxzvmmpptskutmpsswnnlznmo: ServingLib: public transport-neutral JSON-RPC dispatch. dispatch_json_rpc (Rust) and dispatchJSONRPC (Swift) take a request body and a JSON-RPC handler and return the reply frame: a parse failure answers -32700 with a null id and a 'Parse error: ' message, an envelope that does not decode answers -32600 with a null id, and a valid request returns the handler's reply (none for no reply). The HTTP serving route calls it with unchanged bytes, so a transport that is not HTTP uses the same framing. The route's parse and invalid-request tests move to the new dispatch tests in both ports.

## 3.1.1 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 3.1.2 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 3.2.0 -- 2026-12-16

- rusutrlstyrosyzqnqzrowooutlypuwk: ServingLib: eight-key out-of-order sort row in both ports (Swift JSONRPCSortedKeysTests.swift, Rust frames/jsonrpc_sorted_keys_tests.rs), so an unsorted Swift encoder fails; SPEC and INTERFACE (with public twins) state that JSONValue.encoded() writes object keys in UTF-8 byte order at every depth in both ports.

## 3.2.1 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 3.2.2 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
