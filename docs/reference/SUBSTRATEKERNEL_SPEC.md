---
title: SubstrateKernel Specification
version: 2.1.1
status: active
date: 2026-12-23
description: "Behavioral specification for SubstrateKernel: invariants, conformance requirements, and the contract it guarantees. 1.7.0: spec-sync to the code after the spec gaps listed in § 9 were closed in both ports. § 5.3 states the runtime selection list, the availability filter and the measured admission per port. § 5.1 and § 5.4 add the batch float SimHash method, its bit-identity argument and its crossover. § 7 names the RFC 6234 cases, the audit content-ID vector and both renderings of the HammingNN CRC. § 9 lists the remaining gaps."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SUBSTRATEKERNEL_INTERFACE.md
  - docs/reference/SUBSTRATETYPES_SPEC.md
  - docs/reference/SUBSTRATEML_SPEC.md
  - docs/reference/SUBSTRATELIB_SPEC.md
---

# SubstrateKernel Specification

## § 1: What this package is

SubstrateKernel is the hot-path layer of the substrate. Any
operation that runs in the §17.6 measured fast path of the cookbook
(SimHash signing, Hamming distance over large vectors, OR-reduce,
the audit-log per-event hash, the bit-field write into a packed
bitmap) has its scalar reference here, its kernel-dispatched
implementations here, and its conformance vectors here.

This package is a **Lib**: pure functions and value types with no
managed state. The `SubstrateKernel` protocol declares the dispatch
surface; concrete kernels (`ScalarKernel`, `SimdKernel`, `NeonKernel`,
`MetalKernel`) implement it. Selection is at runtime
via `PortableKernel.kernelForCurrentPlatform()` (Swift) /
`PortableKernel::for_current_platform()` (Rust). It walks an ordered
priority list and returns the first kernel that is available on the
current device and admitted by the measured decisions (§ 5.3). Every
backend produces bit-identical output to `ScalarKernel` on every input
(I-7).

The dispatch surface is *separable from* the algebra primitives that
live in SubstrateTypes. SubstrateTypes provides `Hamming.distance256`
as a scalar reference function in its own right; SubstrateKernel
provides `kernel.hammingDistance256(_:_:)` as a runtime-dispatched
fast path. Both must compute the same value. This duality is
deliberate: tests and small-batch consumers call the scalar
reference directly; large-batch hot-path consumers call the
dispatched kernel.

## § 2: Scope

This specification defines:

- The `SubstrateKernel` protocol: the dispatch surface for
  hot-path operations.
- The scalar kernel (`ScalarKernel`): the canonical reference
  implementation, the oracle.
- The platform-optimized kernels: `SimdKernel`, `NeonKernel`,
  `MetalKernel`. Each is conformance-gated against `ScalarKernel`.
- The dispatch entry point: `PortableKernel.kernelForCurrentPlatform()`
  (Swift) / `PortableKernel::for_current_platform()` (Rust).
- The `BitField` primitive: the substrate's parametric bit-field
  write/read used by every kit-level bit operation.
- The `SHA256` primitive: used by `AuditGate` for the content-ID
  hash on every audit event.
- The `HammingNN` primitive: Hamming nearest-neighbor over a
  candidate set, intended for recall. No product package calls it in
  either port; the kernel-level top-K that EngramLib uses is a separate
  function (§ 5.1, § 9 item 5).
- The `FloatVecOps` primitive: IEEE-754 scalar float-vector operations
  (`l2Norm`, `l2Normalize`, `dot`, `cosine`); the canonical reference
  for embedding normalization and similarity, consumed by `SubstrateML`.
- The `Int8Vec` primitive: symmetric per-vector absmax int8 quantisation
  (`quantize`, `dequantize`, `dotQuery`); the encoder span-vector storage
  and similarity contract ratified by the Encoder Rerank Program.
- The `GrantHKDF` primitive (Rust `hkdf` module): RFC 5869 HKDF-SHA256
  key derivation (`deriveKey` / `derive_key`) and RFC 2104 HMAC-SHA256
  (`hmac`) over the in-package `SHA256`; used for grant scope-key
  derivation and keyed commitments. See § 5.10.
- The `PBKDF2` primitive (Rust `pbkdf2` module): RFC 8018 PBKDF2-HMAC-SHA256
  password-based key derivation (`deriveKey` / `derive_key`) over
  `GrantHKDF.hmac` (Rust `hkdf::hmac`). See § 5.11.

This specification does NOT define:

- API signatures: those live in `SUBSTRATEKERNEL_INTERFACE.md`.
- The value types these kernels operate on: those live in
  `SUBSTRATETYPES_SPEC.md` (`Fingerprint256`, `HyperplaneFamily`,
  etc.).
- ML algorithms over these primitives: those live in
  `SUBSTRATEML_SPEC.md`.
- The orchestration that uses these primitives (`AuditGate` calls
  `BitField` and `SHA256`; verb mechanics): that lives in
  `SUBSTRATELIB_SPEC.md`.

## § 3: Position in the kit family

```
   SubstrateLib            (orchestration: verbs + automaton; AuditGate
     │      │               consumes Kernel)
     │      ▼
     │    SubstrateML      (ML algorithms over these primitives)
     │      │
     ▼      ▼
   SubstrateKernel         ← THIS PACKAGE
     │          │
     ▼          ▼
   SubstrateTypes          IntellectusLib
   (Layer 1: the value     (zero-dependency telemetry
    types this package      leaf, § 8.4)
    operates on)
```

Arrows point from a package to a package it depends on. SubstrateML
and SubstrateLib also depend on SubstrateTypes and IntellectusLib
directly; those edges are left out of the drawing.

**Depends on:** `SubstrateTypes` and `IntellectusLib`, in both ports
(`packages/libs/SubstrateKernel/Package.swift` target dependencies;
`packages/libs/SubstrateKernel/rust/Cargo.toml` `substrate-types` and
`intellectus-lib`). Neither depends back on SubstrateKernel.

**Consumed by** (manifest dependencies, not comments; the validation
harness and app outside `packages/` and `apps/` also declare it):

- Swift (`.package(path:)` plus a target dependency in `Package.swift`):
  SubstrateLib, SubstrateML, EngramLib, LatticeLib, LocusKit,
  SynapseKit, CorpusKit, GeniusLocusKit, and the `apps/mootx01` app
  package.
- Rust (`substrate-kernel = { path = … }` in `Cargo.toml`): SubstrateLib,
  SubstrateML, EngramLib, LatticeLib, ContextDistillLib, LocusKit,
  SynapseKit, CorpusKit (both the `rust` and `rust/providers` crates),
  GeniusLocusKit, ModelRuntimeKit, and the `apps/mootx01` and
  `apps/moot-math-speedtest` binaries.

What the Swift consumers call. Built from non-comment uses of this
package's public symbols in each consumer's `Sources/`. `SHA256` is
counted only where it resolves to this package's `SHA256.hash(_:)`;
files that call CryptoKit's `SHA256.hash(data:)` are not counted.

- `SubstrateLib`: `BitField` (`AuditGate`), `SHA256` (`AuditGate`,
  `MerkleHash`, `KeyedCommitmentAudit`), `GrantHKDF.hmac`
  (`KeyedCommitment`).
- `SubstrateML`: `PortableKernel.kernelForCurrentPlatform`
  (`FloatSimHash`, `TierContributionFingerprint`) and the kernel's
  `floatSimHashProject` (`FloatSimHash`). Its one `SHA256` call
  (`ConflictProjection`) is CryptoKit's.
- `EngramLib`: `PortableKernel.kernelForCurrentPlatform` (`EngramLib`).
- `LatticeLib`: `SHA256` (`FDCSemanticRanker`).
- `LocusKit`: `BitField` (adjective, operational and provenance bitmap
  reads and writes across the entity and store files), `SHA256`
  (`MerkleRollup`), `PortableKernel.kernelForCurrentPlatform`
  (`BundleMaterializer`).
- `SynapseKit`: `FloatVecOps` (`RIRepresentationStore`), `Int8Vec`
  (`RIRepresentation`, `VectorStore+DirectSpans`).
- `CorpusKit`: `BitField` (`CorpusIndexStateOperational`), `SHA256`
  (`BundleStore`, `SpanEncoderFactory`), `FloatVecOps` (the
  `CorpusKitProviders` embedding providers, `LsaProvider`,
  `DistributionalPooling`, `SpanEncoder`).
- `GeniusLocusKit`: `BitField` (`ConsolidationCycle`,
  `FactExtractionDuty`, `FactQualificationWorkflow`), `SHA256`
  (`LagrangeDecayKey`, `DatasetSignatures`, `UnifiedAuditLog`),
  `GrantHKDF.deriveKey` (`ScopeKeyVault`), `Int8Vec`
  (`FactVectorEncode`, `SpanEncodeDuty`).
- `apps/mootx01`: `Int8Vec` (`SpanEncodeBackfill`). Its `SHA256` calls
  are CryptoKit's.

No Swift consumer names `HammingNN`, `HammingNNHit`, `ScalarKernel` or
`SimdKernel` outside a comment.

## § 4: Invariants

- **I-7.** Every hardware-dispatched kernel produces bit-identical
  output to `ScalarKernel` on every input. This is conformance-gated
  at every commit.
- **I-25.** Each kernel-dispatched operation has *one* canonical
  algebraic definition (in SubstrateTypes) and *one* canonical scalar
  reference (here in SubstrateKernel). Multiple hardware-dispatched
  bodies are admitted; multiple definitions are not.
- **I-30.** The substrate ships as four packages. SubstrateKernel is
  Layer 2.

Kernel-specific:

- **K-1.** Dispatch is non-allocating on the hot path. A kernel call
  on an N-fingerprint batch performs O(1) allocations regardless of N.
- **K-2.** Selection is deterministic per device:
  `PortableKernel.kernelForCurrentPlatform()` /
  `PortableKernel::for_current_platform()` picks the same backend on
  every call for a given device. Backend selection may be overridden
  for testing via `PortableKernel.kernel(of:)` /
  `PortableKernel::of_kind()`.
- **K-3.** A kernel that cannot run on the current device (e.g. Metal
  on a non-GPU host) does not throw: it is filtered out of the
  selection list before dispatch.
- **K-4.** `BitField` writes preserve every bit outside the addressed
  field. A write that addresses bits `[shift, shift+width)` reads the
  prior value of every other bit and writes them through unchanged.

## § 5: Behavioral contracts

### § 5.1 The `SubstrateKernel` protocol

Every kernel implements the protocol's surface:

- `popcount64(_ x: UInt64) -> Int`
- `hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int`
- `orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256`
- `hammingTopK(probe:candidates:k:) -> [(index:Int, distance:Int)]`
- `simhashCompute(subhashes:[UInt64], families:[HyperplaneFamily]) -> Fingerprint256`
  (Swift; Rust uses `simhash_block(input:&[u64], family:&HyperplaneFamily) -> u64`
  per block: see INTERFACE § 2 for the sanctioned idiom split)
- Batched variants (`hammingDistanceBatch`, `simhashBlockBatch`,
  `orReduceBatch`, `countFold256`, `countFoldBatch`) with default impls.
- `floatSimHashProject(vector:[Float], planes:FloatSimHashPlanes) -> Fingerprint256`
  (Swift) / `float_simhash_project(vector:&[f32], planes:&FloatSimHashPlanes) -> Fingerprint256`
  (Rust): the dispatch home for `SubstrateML.FloatSimHash.project`
  (the float variant the embedding providers use). See § 5.4.
- `floatSimHashProjectBatch(vectors:[[Float]], planes:FloatSimHashPlanes) -> [Fingerprint256]`
  (Swift) / `float_simhash_project_batch(vectors:&[&[f32]], planes:&FloatSimHashPlanes, out:&mut [Fingerprint256])`
  (Rust): the batch form over N vectors that share one set of planes. The
  protocol default maps the single-vector method. `SimdKernel` overrides it.
  See § 5.4.

Implementations vary in their dispatch strategy (loop unrolling,
SIMD width, GPU offload) but every implementation produces the same
result on the same input. This is the I-7 conformance contract.

### § 5.2 ScalarKernel: the canonical reference

`ScalarKernel` is implemented in pure Swift / pure Rust with no
hardware-specific intrinsics, no allocation beyond what's strictly
necessary, no parallelism. It is the *oracle*: every other backend
is conformance-gated against it.

Scalar implementations may not be the fastest, but they are the
clearest. When debugging a kernel discrepancy, scalar is the
reference for what the answer *is*; the dispatched backend is the
suspect.

### § 5.3 SIMD / NEON / Metal kernels

Hardware-optimized backends. Runtime selection walks an ordered
priority list and returns the first kernel that passes two checks: it is
**available** on this host, and it is **admitted** by a measured decision.
`ScalarKernel` is always available and always admitted, so the walk always
ends with a kernel.

The Swift priority list (`PortableKernel.selectionPriority`), highest first:

1. `MetalKernel`: GPU. Available when the host has a default Metal device,
   probed once per process. Not admitted. DECISION_PHASE_2_FINAL_SELECTION_2026-05-18
   records that NeonKernel and MetalKernel "do not participate in production
   dispatch". On the Hamming batch MetalKernel measured 58x slower than
   SimdKernel at N=1M, with a dispatch floor of about 70 µs.
2. `NeonKernel`: `import simd` over `SIMD32<UInt8>` (`PortableKernel-NEON.swift`).
   Available on arm64. Not admitted. DECISION_HAMMING_BACKENDS_2026-05-17
   measured it 193x slower than SimdKernel for Hamming distance.
3. `SimdKernel`: `import simd` over `SIMD4<UInt64>` (`PortableKernel-SIMD.swift`).
   Available wherever the package builds. Admitted on arm64 only.
4. `ScalarKernel`: the terminal entry.

Because Metal and NEON are not admitted, the default path never chooses them
and never runs the Metal probe. On arm64 the default is `SimdKernel`; on every
other architecture it is `ScalarKernel`. Metal and NEON are reached only by an
explicit request through `kernel(of:)`. `kernel(of: .neon)` returns `NeonKernel`
on any host, and `kernel(of: .metal)` returns `MetalKernel` when a default
device exists and `ScalarKernel` otherwise.

The Rust priority list (`SELECTION_PRIORITY`) is `Simd`, then `Scalar`. `Simd` is
available only when the crate is built with `simd-nightly`, and it is admitted
only on aarch64. Rust has no Metal or NEON kernel, and `is_admitted` refuses every
kind except `Simd` and `Scalar`. `for_current_platform()` therefore returns
`SimdKernel` only on aarch64 with `simd-nightly`, and `ScalarKernel` otherwise.

`BnnsKernel` is not part of this package. It was measured on 2026-06-06
(apple-m5-max, macOS 26.5) and disposed of: slower than SimdKernel on every
op, with BNNSGraph matmul crashing on current macOS. See the measured OR-reduce
selection, the measured Hamming selection, and the measured SimHash selection
addenda for the disposal numbers.

Further Rust facts:

- `KernelKind::Simd` exists in every Rust build, with or without
  `simd-nightly`. Without the feature, the `kernel_simd` module is not
  compiled and `PortableKernel::of_kind(KernelKind::Simd)` returns
  `ScalarKernel`; `for_current_platform()` returns `SimdKernel` only on
  aarch64 with the feature enabled, and `ScalarKernel` otherwise.
- `Avx512HammingKernel` (`kernel_avx512.rs`, compiled on x86_64 only)
  is an AVX-512 VPOPCNTQ backend for the Hamming ops. It is explicit-only:
  `PortableKernel::of_kind(KernelKind::Avx512)` returns it only on x86_64
  when `has_avx512_vpopcntdq()` confirms `avx512f` + `avx512vpopcntdq`;
  otherwise it returns `ScalarKernel`. `for_current_platform()` never selects
  it, and the selection predicates `is_available(Avx512)` and
  `is_admitted(Avx512)` remain false, fixed per build. For a dispatcher result,
  `kind() == Avx512` means the AVX-512 Hamming path is live. This is a
  Hamming-family label only: `simhash_block` and `or_reduce_256` remain scalar,
  and the other non-Hamming operations use scalar/default implementations.
  Direct construction with `Avx512HammingKernel::new()` is safe on every
  x86_64 host: each Hamming path checks CPUID before any AVX-512 intrinsic
  and takes the scalar path without the features. Direct instances retain
  `kind() == Avx512` on either path; output is bit-identical to `ScalarKernel`.
  The twin tests `avx512_kind_only_when_hamming_path_is_live` (Rust) and
  `avx512KindOnlyWhenHammingPathIsLive` (Swift, which has no AVX-512 kernel)
  pin the dispatcher's kind. The canonical-vector comparison
  `of_kind_avx512_canonical_vectors_scalar_identical_on_this_host` runs on
  every host, comparing scalar to scalar without the features; direct x86_64
  tests cover the struct's guarded scalar path. The hardware test
  `avx512_vpopcntdq_conformance_on_canonical_vectors` is `#[ignore]`d and
  runs only with `--ignored` on an AVX-512 VPOPCNTDQ host.

### § 5.4 Float-input SimHash projection (dispatch promotion)

The float-input SimHash projection, `SubstrateML.FloatSimHash.project`,
which the embedding providers (FDC, distributional, named-model) call to
turn a dense float vector into a `Fingerprint256`, is a dispatch op of this
surface, with `ScalarKernel` as the canonical oracle (I-25). The projection
is reached through two protocol methods:

- `floatSimHashProject` / `float_simhash_project` projects one vector. No
  backend overrides it: every kernel uses the scalar default, which is the
  protocol-extension default in Swift and the trait default in Rust.
- `floatSimHashProjectBatch` / `float_simhash_project_batch` projects N vectors
  that share one `FloatSimHashPlanes`. The protocol default maps the
  single-vector method. `SimdKernel` overrides the batch method: in Swift in
  `PortableKernel-SIMD.swift`, in Rust in `kernel_simd.rs` under `simd-nightly`.

The `SimdKernel` batch override has these properties:

- **Vertical SIMD over hyperplanes.** Each `SIMD4<Float>` lane carries one
  hyperplane's signed-sum accumulation, and the four lanes of a group are four
  consecutive planes. The ±1 plane layout is built once per batch and reused for
  every vector. The parallelism is *across* hyperplanes, never a split of one
  reduction.
- **Bit-identical to `ScalarKernel`.** Each lane adds `±vector[i]` in coordinate
  order `i = 0..<dim`, which is the same sequence of IEEE operations as the scalar
  path. The product is an exact sign flip, so the result is the same whether or
  not the multiply and add are fused. The strict `> 0` test matches the scalar
  test. The output is therefore identical across ports and backends, which keeps
  the engram a stable Hamming key.
- **Crossover 4.** Below `FLOAT_SIMHASH_BATCH_CROSSOVER` (Rust) and
  `floatSimHashBatchCrossover` (Swift), which are both 4, the batch method runs the
  per-vector path for every vector. At and above that count the vertical SIMD path
  runs. The value 4 is the spec figure. No benchmark in this package derives or
  measures it.
- **Guards.** An empty vector yields `.zero`. A non-empty vector whose length is
  not `planes.dim` fails the same check as the single-vector path: a precondition
  in Swift, an assertion in Rust. The Swift override also requires `signBits` to
  hold at least `ceil(256 * dim / 64)` words. The Rust override asserts that
  `vectors` and `out` have the same length.
- **Callers.** SubstrateML's `projectBatch` / `project_batch` call the op; nothing
  above SubstrateML calls those yet (SUBSTRATEML_SPEC § 5.10). Provider wiring is
  measured 1.2 work (ruling R-151).
- **No Metal backend for this op.** No Metal shader exists for the float projection,
  and no measurement in this package covers it. The nearest decision is
  DECISION_PHASE_2_FINAL_SELECTION_2026-05-18, Phase 2.γ-3, which declined
  MetalKernel for the bitmap SimHash block path. Its figures were a ~70 µs dispatch
  floor and a ~59 ns per-call slope, giving N ≈ 1186 as "outside measurable range".
  The decision's revisit trigger is a dreaming-daemon batch index-build pass with
  N >> 1000 inputs per call, together with a Metal dispatch floor that improves on
  future hardware. Apply that trigger to the float projection only after a
  measurement of its own.

### § 5.5 BitField

`BitField.writeField(_ value:Int64, into bitmap:Int64, shift:Int, width:Int)`
writes `value` into a packed `Int64` bitmap at the given shift and
width, masking out the prior bits in that range and ORing the new
value in. The operation is one read-modify-write; the read of the
prior value is required for K-4.

`BitField.extractField(_ bitmap:Int64, shift:Int, width:Int)` reads
`width` bits from the packed bitmap starting at `shift`, right-shifted
to the low bits of the returned `Int64`.

`BitField.maskedEquals(_ bitmap:Int64, mask:Int64, expected:Int64)` is
the comparison counterpart: returns true iff `(bitmap & mask) == expected`.
The `mask` and `expected` share the same bit range (caller must
pre-shift `expected` into the field's position).

### § 5.6 SHA256

`SHA256.hash(_ bytes:[UInt8])` computes a 32-byte SHA-256 over the input.
Used primarily by `AuditGate` for the content-ID hash on every
audit event.

Wiping: Swift wipes three buffers before the function returns: the padded
tail, the message schedule and the hash state (`secureZero`,
`SHA256.swift:204-210`, called from the `defer` at `SHA256.swift:68-72`).
Full 64-byte blocks are read straight from the caller's input, so the
padded tail holds the only padded copy of the message on the Swift side.
Rust wipes the padded message, the message schedule and the hash state
(`secure_zero`, `sha256.rs:141-148`). The working variables and the round
temporaries are not wiped, and the Rust returned digest can leave copies
in dead stack frames. The caller's input bytes are not wiped by this
module.

Performance: the Swift block loop reads full blocks in place through an
unsafe buffer and copies only the padded tail into a private 128-byte
buffer. This is a speed change only: the output is byte-identical.

### § 5.7 HammingNN

`HammingNN.topK(anchor:candidates:k:blocks:)` finds the top-K
nearest fingerprints in the candidate set by Hamming distance to the
anchor. `candidates` iterates `(rowID: UUID, fingerprint: Fingerprint256)`
pairs. The result is sorted ascending by distance. Ties are broken by
`rowID.uuidString` ascending (not candidate index): this gives
deterministic, reproducible results across runs and Swift/Rust ports.

### § 5.8 FloatVecOps

Scalar IEEE-754 float-vector operations. The canonical reference that
`SubstrateML.FloatSimHash` and any embedding-normalization consumer
must match bit for bit. No hardware intrinsics, no BLAS; the scalar
path is the conformance oracle.

`FloatVecOps.l2Norm(_ v:[Float]) -> Float`: Euclidean norm.
Accumulates `sum(x*x)` in coordinate order then takes `sqrt`. Returns
`0.0` for an empty vector.

`FloatVecOps.l2Normalize(_ v:[Float]) -> [Float]`: L2-normalise.
Returns the zero vector unchanged when the norm is zero (the
"no information" signal that projects to `Engram.zero` through
`FloatSimHash`). Operation sequence is fixed: sum-of-squares →
guard on zero → `invNorm = 1.0 / sqrt(normSq)` → element-wise
multiply. This exact sequence is the bit-identity contract both
ports must reproduce.

`FloatVecOps.dot(_ a:[Float], _ b:[Float]) -> Float`: dot product.
Precondition: equal lengths (panics in both debug and release builds).

`FloatVecOps.cosine(_ a:[Float], _ b:[Float]) -> Float`: cosine
similarity for L2-normalised unit vectors. For unit vectors equals
the dot product. Callers must normalise both inputs first; a debug
precondition fires when either norm deviates from 1.0 by more than
1e-5.

The Rust `float_vec_ops` module (`l2_norm`, `l2_normalize`, `dot`,
`cosine`) is byte-identical to the Swift implementation. The Rust
`l2_normalize` uses `1.0 / norm_sq.sqrt()` explicitly (not `.recip()`)
to guarantee the same bit pattern as Swift's
`1.0 / normSq.squareRoot()`.

### § 5.9 Int8Vec

Symmetric per-vector int8 quantisation for encoder span vectors, ratified
by the Encoder Rerank Program (ENCODER_RERANK_CONTRACT §4, SYNAPSEKIT_SPEC
§ I-4a). The quantised bytes are persisted in SynapseKit's `vectors` rows
(`kind = 2`) and compared across ports, so `q` and `scale` are
bit-for-bit conformance-gated on the shared fixture
`packages/kits/SynapseKit/Tests/Fixtures/encoder/int8_vectors.json`.

**Quantisation policy: the bit-identity contract:**

```
quantize(v):                    v is an L2-normalised float32 vector
  max   = max_i |v_i|           (exact comparisons only, no arithmetic)
  scale = max / 127             (one IEEE-754 float32 division;
                                 scale = 1 when max == 0, q all zero)
  q_i   = clamp(round(v_i / scale), −127, 127)
          round = half away from zero (Swift Float.rounded() default,
          Rust f32::round); one float32 division per element.
  Why 127 not 128: symmetric ±127 keeps −128 out of the codebook so
  negation is closed and no value saturates asymmetrically.

dequantize(q, scale):  v̂_i = Float(q_i) × scale  (one float32 multiply)

dotQuery(u, q, scale):          u is an L2-normalised float32 query
  acc = 0; for i: acc += u_i × Float(q_i)  (float32, in index order,
                                             no fused multiply-add)
  return acc × scale
  The single multiply by scale after the loop is the contract: cheaper
  than scaling every term and the operation order the fixture's
  dot_query values were produced with. No renormalisation; the
  quantisation error is accepted by design (§4).
```

Preconditions are caller bugs checked with `precondition` / `assert_eq!`:
`dotQuery` / `dot_query` requires `u.count == q.count`.

The Rust port is the `int8_vec` module (`int8_vec.rs`) with free
functions `quantize`, `dequantize`, `dot_query`. Both ports are
bit-identical on the shared fixture and `dotQuery` agrees within 1e-5.

### § 5.10 GrantHKDF (HKDF-SHA256 and HMAC-SHA256)

Key derivation and keyed hashing built only on the § 5.6 `SHA256`
primitive: no system crypto library, so the bytes are identical on
Apple silicon and Linux. Swift exposes them as static functions on
`GrantHKDF` (`GrantHKDF.swift` and its `GrantHKDF+*.swift` extensions);
Rust as free functions in the `hkdf` module (`hkdf.rs` and `hkdf/`).

`GrantHKDF.deriveKey(inputKeyMaterial:salt:info:outputByteCount:)` /
`hkdf::derive_key(ikm, salt, info, output_byte_count)`: RFC 5869
HKDF-SHA256. The salt is a string, encoded as UTF-8 bytes and used as
the HMAC key of the extract step:

```
prk = HMAC-SHA256(key = utf8(salt), data = ikm)          (extract, RFC 5869 §2.2)
T(0) = empty;  T(i) = HMAC-SHA256(prk, T(i-1) || info || i)  (expand, §2.3)
okm  = first outputByteCount bytes of T(1) || T(2) || …
```

A second public form takes the salt as bytes and uses them as the
extract key unchanged: Swift
`GrantHKDF.deriveKey(inputKeyMaterial:salt:info:outputByteCount:)` with
`salt: [UInt8]` (an overload beside the string form, as `PBKDF2` takes its
salt), Rust `hkdf::derive_key_with_byte_salt(ikm, salt, info,
output_byte_count)` with `salt: &[u8]`. The string form is that form over `utf8(salt)`,
so the two give the same key for the same salt bytes. ServingLib's
first-party key derivations use the byte form, because their salts are
bytes: 32 zero bytes, a descriptor digest or a transcript hash (ADR 0044).

`outputByteCount` is at most 255 × 32 = 8160 bytes (the RFC 5869
limit); a larger request is a caller bug and traps in both ports
(`precondition` / `assert!`), in both forms. Grant scope keys use 32 bytes.

`GrantHKDF.hmac(key:data:)` / `hkdf::hmac(key, data)`: RFC 2104
HMAC-SHA256, `SHA256((K ⊕ opad) || SHA256((K ⊕ ipad) || data))` with a
64-byte block; a key longer than 64 bytes is hashed first. It is public
because SubstrateLib's keyed-commitment API computes HMAC-SHA256 over
canonical leaf payload bytes with it.

Both ports are byte-identical. They are tested on the RFC 5869
Appendix A.1, A.2 and A.3 vectors (PRK and OKM for A.1 and A.2; OKM for
A.3), the RFC 4231 HMAC-SHA256 test cases 1, 2 and 6, and a cross-port
grant scope-key vector that both ports assert to the same expected
bytes. RFC 4231 test case 6 uses a 131-byte key, which exercises the
hashed-key branch of `hmac`. RFC 5869 Appendix A.2 uses an 80-byte IKM,
an 80-byte salt, an 80-byte info, L = 82, and OKM `b11e398d…`; both
ports run it against that vector. The byte-salt form is tested on the
RFC 5869 A.1, A.2 and A.3 OKM, with A.3 passing an empty salt. A twin
test in each port checks that the string form equals the byte form over
`utf8(salt)`, on the grant-domain salt and on an 80-byte `"a"` salt. No
vector in either port is derived from CryptoKit or any other library.

Wiping: the PRK (in both `deriveKey` forms / `derive_key_with_byte_salt`), every T(n), and the HMAC intermediates
(the hashed key for a key longer than 64 bytes, the key block, ipad, opad,
inner input, outer input and inner digest) are wiped once they are no
longer needed. The `expand` accumulator is the key that `expand` returns,
so it is caller-owned and is not wiped on the path that returns it. The
Swift port returns it whole when the length is a multiple of 32 bytes; for
any other length it copies the prefix out and wipes the original. The Rust
port always returns it, and wipes only the bytes past `length` before
truncation.
Only storage this module allocates and owns is wiped. The caller-owned
inputs (`inputKeyMaterial`, `info`, and the `key` and `data` arguments
of `hmac`) are never wiped, and the Swift runtime may hold copies of
them. The salt, in either form, is caller-owned and is not wiped. The
returned key material is caller-owned, and this module cannot wipe it.

### § 5.11 PBKDF2 (PBKDF2-HMAC-SHA256)

Password-based key derivation built on the § 5.10 `hmac`, so it too has no
system crypto dependency and the bytes are identical on Apple silicon and
Linux. Swift exposes it as a static function on the `PBKDF2` enum
(`PBKDF2.swift`); Rust as a free function in the `pbkdf2` module
(`pbkdf2.rs`).

`PBKDF2.deriveKey(password:salt:iterations:outputByteCount:)` /
`pbkdf2::derive_key(password, salt, iterations, output_byte_count)`:
RFC 8018 §5.2 PBKDF2 with HMAC-SHA256 as the PRF (hLen = 32):

```
U_1 = HMAC-SHA256(key = P, data = S || INT_32_BE(i))
U_j = HMAC-SHA256(key = P, data = U_{j-1})        for j = 2 … c
T_i = U_1 ⊕ U_2 ⊕ … ⊕ U_c                          for i = 1 … ceil(dkLen / 32)
DK  = T_1 || T_2 || … truncated to dkLen bytes
```

The iteration count is a `UInt32` / `u32`; the output length is an `Int` in
Swift and a `usize` in Rust (port idiom).

Invalid parameters return `nil` / `None`, before anything is allocated
(`PBKDF2.swift:66-68`; `pbkdf2.rs:47-52`), when:

- `iterations` is 0;
- the output length is 0 (Swift: 0 or negative; a Rust `usize` cannot be
  negative);
- the output length exceeds (2^32 − 1) × 32 = 137,438,953,440 bytes
  (RFC 8018 §5.2 step 1, "derived key too long"). On a 32-bit Rust target no
  `usize` reaches this limit.

This differs from § 5.10 on purpose. HKDF's output length is a fixed value in
the calling code, so an overlong request is a caller bug and traps. PBKDF2's
iteration count and output length are caller data, not fixed values in the
calling code, so an invalid value returns no key instead of trapping.

Both ports are byte-identical. They are tested on RFC 7914 §11 vectors 1
(`"passwd"`, `"salt"`, c = 1, 64 bytes) and 2 (`"Password"`, `"NaCl"`,
c = 80000, 64 bytes), the PBKDF2-HMAC-SHA256 vectors for
`"password"` / `"salt"` at c = 1, 2 and 4096 (32 bytes), and the 40-byte
`"passwordPASSWORDpassword"` / `"saltSALTsaltSALTsaltSALTsaltSALTsalt"`
vector at c = 4096, which spans two blocks and truncates the second (§ 7).

Wiping, Swift: each `S || INT_32_BE(i)` block input is wiped once U_1 is
computed, each U_{j-1} once U_j replaces it, the last U once its block is done,
and each T once it is copied into the accumulator (`secureZero`). The accumulator is the returned
key when the output length is a whole number of 32-byte blocks and is then
not wiped; for any other length the prefix is copied out and the whole
accumulator wiped. Buffers are reserved at their final size, so no append
reallocates and frees a secret-holding buffer unwiped.

Wiping, Rust: each U_{j-1} is overwritten in place by U_j; the last U and
each T are wiped once T is copied into its block, the block input once every
block is done, and the bytes of the final block past the output length before
truncation (`secure_zero`, `pbkdf2.rs:73-79`). The accumulator is always the
returned key. The wipe covers the named bindings only: `hmac` returns each U
as a `[u8; 32]` by value, so compiler-generated moves and return-slot copies
can remain in dead stack frames and are not wiped.

In both ports the caller-owned `password` and `salt` are never wiped (the
Swift runtime may hold copies of them), and the returned key is caller-owned:
this module cannot wipe it.

## § 6: Error model (conceptual)

`SubstrateKernel` does not raise errors on its public surface. Inputs
that would produce errors are rejected at the SubstrateTypes layer
(e.g. `Fingerprint256(bytes:)` throws on a wrong-sized byte input)
before reaching a kernel. `PBKDF2.deriveKey` / `pbkdf2::derive_key`
returns `nil` / `None` when the iteration count is 0 or the output
length is not positive or is over (2^32 - 1) × 32 bytes (§ 5.11); that is not an
error raised.
Kernel-internal allocation failures
(unlikely; the hot path is non-allocating per K-1) bubble up as the
host language's standard allocation-failure behavior.

## § 7: Conformance requirements

Every kernel that ships against the `SubstrateKernel` protocol is
gated by:

- **Hot-path vector match (I-7):** every operation, on every input
  in the shared conformance vector set, produces bit-identical
  output across all selected backends.
- **`BitField` round-trip vectors:** writeField then extractField
  returns the original value; bits outside the field range are
  preserved per K-4.
- **`SHA256` vectors:** the NIST FIPS 180-4 published vectors (empty
  string, `"abc"`, the 56-byte two-block input, one million `'a'`) and
  the 32-byte digest-length invariant, in both ports. The RFC 6234
  SHA-256 test cases 1, 2, 3, 4, 6, 8 and 10, and the `randomtest` chain
  seeded with `SHA256_SEED` for four rounds, run through the byte API in
  both ports. RFC 6234 cases 5, 7 and 9 are not carried: they are
  bit-length messages, and the byte API takes whole bytes only. That is a
  fact about the API. The substrate-specific audit content-ID preimage
  (95 bytes) is checked against its pinned SHA-256 digest in both ports.
  The length sweep covers every message length from 0 to 200 bytes (byte
  i of the input is i mod 251), and a 3,890,000-byte message that ends
  mid-block. Both ports check each digest against a pinned value from an
  independent implementation. The Rust `sha256` module also checks two
  padding-boundary digests (55 and 64 bytes), computed with
  `shasum -a 256` and cross-checked with Python `hashlib`. Test locations:
  `Tests/SubstrateKernelTests/SHA256Tests.swift`;
  `Tests/SubstrateKernelTests/SHA256SweepTests.swift`; `rust/src/sha256.rs`,
  `rust/tests/sha256_vectors.rs` and `rust/tests/sha256_sweep.rs`.
- **`HammingNN` vectors:** top-K results match the expected hits of the
  32-case harness vector in both ports
  (`Tests/Fixtures/hamming_nn_vectors.txt`, converted from `hamming_nn.json`).
  The serialized-output CRC is pinned in both renderings: CRC-32/ISO-HDLC of
  the serialization is `0xf115c6ea`, and the harness text form (the same four
  bytes little-endian, through `HexCoding.u32`) is `0xeac615f1`, the stored
  `output_crc32`. Tie-breaking order has its own Swift tests
  (`HammingNNTopKTieBreakTests.swift`). Test locations:
  `HammingNNConformanceVectorTests.swift`;
  `rust/tests/hamming_nn_conformance_vector.rs`.
- **`GrantHKDF` vectors (§ 5.10):** RFC 5869 Appendix A.1, A.2 and A.3
  HKDF vectors, RFC 4231 HMAC-SHA256 test cases 1, 2 and 6, and the
  cross-port grant scope-key vector, byte-identical in both ports
  (`HKDFTests.swift`; `rust/src/hkdf/tests.rs`).
- **`PBKDF2` vectors (§ 5.11):** RFC 7914 §11 vectors 1 and 2, the
  `"password"` / `"salt"` vectors at c = 1, 2 and 4096, the 40-byte
  two-block truncation vector, and the invalid-parameter cases (zero
  iterations, zero length, a length over the RFC 8018 limit), byte-identical
  in both ports. Expected values are literals, cross-checked against Python
  `hashlib.pbkdf2_hmac`. Swift: 9 unit tests in
  `Tests/SubstrateKernelTests/PBKDF2Tests.swift`, including the Swift-only
  negative-length case; vector 2 (c = 80000) is in the integration group,
  `Tests/Integration/SubstrateKernelIntegrationTests/PBKDF2Vector2Tests.swift`,
  because it takes seconds in a Debug build. Rust: 9 unit-group tests in
  `rust/tests/pbkdf2_vectors.rs`, vector 2 included; the over-limit test is
  built on 64-bit targets only, and there is no negative-length twin because a
  `usize` cannot be negative. Rust also has 2 unit tests in
  `rust/src/pbkdf2_tests.rs` (the `mod tests` of `pbkdf2.rs`) for the private
  block-index helper, which yields i = 1..=block count without overflow at
  `u32::MAX`; Swift has no twin, because `1...UInt32(blockCount)` never steps
  past its upper bound.

The conformance vectors live in `Tests/SubstrateKernelTests/` in the
Swift port, except PBKDF2's vector 2 (above). In the Rust port many of them
are `#[cfg(test)] mod tests` blocks inside each `rust/src/` module;
`rust/tests/` is one integration-test program, `tests/main.rs`, that includes
thirteen files as modules, among them
`avx512_hamming_conformance.rs` (AVX-512 conformance),
`kernel_telemetry_tests.rs` (telemetry), `float_simhash_batch.rs` (batch float
SimHash), `hamming_nn_conformance_vector.rs` (HammingNN vector),
`sha256_vectors.rs` (SHA-256 vectors), `sha256_sweep.rs` (SHA-256 length
sweep and large input) and `pbkdf2_vectors.rs` (PBKDF2 vectors). The runner
puts every one of them in the unit group.

## § 8: Telemetry

### § 8.1 Metric shape

`PortableKernel.kernelForCurrentPlatform()` / `PortableKernel::for_current_platform()`
emits one metric via `IntellectusLib` at the selection site:

| Field | Value |
|-------|-------|
| `name` | `"substrate.kernel.backend_selected"` |
| `value` | `1.0` (event-counter) |
| `tags.backend` | the selected kernel kind's raw string (`"simd"`, `"scalar"`, …) |
| `tags.arch` | compile-time arch tag (`"arm64"` / `"aarch64"` / `"x86_64"` / `"other"`) |
| `ts` | caller-supplied epoch seconds (`Date().timeIntervalSince1970` in Swift; `SystemTime::now()` in Rust) |

The metric is emitted once per factory call. It is a factory-level side-effect,
not a hot-path operation: `kernelForCurrentPlatform()` is called at construction time,
not inside any per-element loop.

### § 8.2 Off-path gate

When monitoring is **off** (the default), the `Intellectus.report(_:)` autoclosure
(Swift) / `report!` macro body (Rust) is **never evaluated**. The off-path cost is a
single `Atomic<Bool>` load + branch (~1 ns, lock-free). No clock is read. No string
tags are allocated. The kernel's conformance-gated math output is therefore completely
unaffected by the telemetry addition.

### § 8.3 No runtime fallback metric

The selection path in `kernelForCurrentPlatform()` walks the priority list
described in § 5.3 and returns the first kernel that is available and admitted.
A `substrate.kernel.fallback` ("fallback rate") metric is **not emitted** from
SubstrateKernel. The walk skips Metal and NEON on every Swift call on every host,
because neither is admitted, so a counter for "a higher-priority kernel was skipped"
would fire on every call and would not indicate a failure. The only selection
metric is `substrate.kernel.backend_selected` (§ 8.1). The fallback rate is N/A
for this kit.

### § 8.4 Dependency addition

SubstrateKernel now depends on `IntellectusLib` (both `Package.swift` and `Cargo.toml`).
`IntellectusLib` is a zero-dependency leaf; adding it as a SubstrateKernel dependency does
not introduce a layering cycle. The in-repo dependency declaration is authorized by
`the package-dependency rule`, which permits a kit to declare a dependency
on another in-repo kit when a recorded decision requires it. The telemetry it enables here is
the single `substrate.kernel.backend_selected` metric described in § 8.1.

## § 9: Known gaps (code does not yet meet this spec)

The contract above stands. The items below are the divergences that
remain open. Items 1, 3, 4 and 6 are closed and are not listed. Items 2 and 5
keep their numbers because other documents cite them (HARNESS_REFERENCE
and the maintainer lane guide).

2. **`FloatVecOps.l2Normalize` is a serial loop (§ 5.8).** § 5.4 does not
   require parallel evaluation, so the serial loop is not a conformance
   failure against this spec. Changelog 1.1.0 described parallel evaluation;
   § 5.4 no longer asks for it. The serial loop stays. Parallel evaluation is
   required only if a measurement shows it pays, and the item is tracked as
   measured work on the 1.2 roadmap (ruling R-125). The batch projection that
   § 5.4 specifies does not depend on `l2Normalize`.
5. **HammingNN in recall (§ 2).** § 2 says `HammingNN` is intended for recall.
   No product package calls `HammingNN` or `hamming_nn::top_k` in non-comment
   code in either port; only the substrate math-performance validation harness
   does. The kernel-level top-K, `hammingTopK` in Swift and `hamming_top_k` in
   Rust, is a different function with an index tie-break. EngramLib and the
   moot-math-speedtest apps call that function, not `HammingNN`. No recall path
   reaches `HammingNN` today.
