---
title: SubstrateKernel Interface
version: 2.1.0
status: active
date: 2026-12-14
description: "Public API surface for SubstrateKernel in both the Swift and Rust ports. 1.7.0: adds the batched float SimHash projection (floatSimHashProjectBatch and float_simhash_project_batch, with the FLOAT_SIMHASH_BATCH_CROSSOVER constant on the Rust side), documents the runtime selection lists, and lists the RFC 6234, audit content-ID and HammingNN CRC conformance suites. The conformance helpers are topKAgrees (Swift) and top_k_agrees (Rust); both return Bool and neither asserts. Avx512HammingKernel is explicit-only. HKDF, HMAC and SHA-256 wipe their internal buffers. RFC 5869 A.1 to A.3 and RFC 4231 TC1, TC2 and TC6 are tested in both ports. Every concordance file:line anchor and test binding re-derived."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/SUBSTRATEKERNEL_SPEC.md
  - docs/reference/SUBSTRATETYPES_INTERFACE.md
---

# SubstrateKernel Interface

## § 1: Package layout

**Swift:** `packages/libs/SubstrateKernel/`

- `Sources/SubstrateKernel/`: 11 files:
  - `PortableKernel.swift`: `SubstrateKernel` protocol + `ScalarKernel`
    + `KernelKind` + `PortableKernel` dispatch namespace
  - `PortableKernel-SIMD.swift`: portable SIMD backend (`SimdKernel`)
  - `PortableKernel-NEON.swift`: ARM NEON backend (`NeonKernel`)
  - `PortableKernel-Metal.swift`: Metal GPU backend (`MetalKernel`)
  - `BitField.swift`: parametric bit-field primitive
  - `SHA256.swift`: SHA-256 primitive
  - `GrantHKDF.swift` and `GrantHKDF+DeriveKey.swift`,
    `GrantHKDF+DeriveKeyByteSalt.swift`, `GrantHKDF+HMAC.swift`: RFC 5869
    HKDF-SHA256 and HMAC-SHA256 (`GrantHKDF`)
  - `PBKDF2.swift`: RFC 8018 PBKDF2-HMAC-SHA256 (`PBKDF2`)
  - `HammingNN.swift`: Hamming nearest-neighbor primitive
  - `FloatVecOps.swift`: scalar float-vector operations (`FloatVecOps`)
  - `Int8Vec.swift`: symmetric per-vector absmax int8 quantisation (`Int8Vec`)
- `Tests/SubstrateKernelTests/`: unit + conformance.
- `Tests/Integration/SubstrateKernelIntegrationTests/`: the integration-group
  target (`PBKDF2Vector2Tests.swift`, RFC 7914 vector 2).
- `Package.swift`: depends on `SubstrateTypes` and `IntellectusLib`
  (the zero-dependency telemetry leaf; SPEC § 8.4).

**Rust:** `packages/libs/SubstrateKernel/rust/`

- `src/lib.rs`: crate root.
- `src/kernel.rs`: `SubstrateKernel` trait + `ScalarKernel` +
  `KernelKind` + `PortableKernel` dispatch.
- `src/kernel_simd.rs`: portable SIMD backend (`SimdKernel`, feature
  `simd-nightly`).
- `src/kernel_avx512.rs`: AVX-512 VPOPCNTQ Hamming backend
  (`Avx512HammingKernel`, x86_64 only; explicit-only, selected by
  `PortableKernel::of_kind(KernelKind::Avx512)` only with avx512f +
  avx512vpopcntdq, otherwise `ScalarKernel`; its hardware conformance test
  is `#[ignore]`d and runs only with `--ignored` on a capable host).
- `src/bit_field.rs`, `src/sha256.rs`, `src/hkdf.rs`, `src/pbkdf2.rs`,
  `src/hamming_nn.rs`.
- `src/float_vec_ops.rs`: scalar float-vector operations (`l2_norm`,
  `l2_normalize`, `dot`, `cosine`).
- `src/int8_vec.rs`: symmetric per-vector absmax int8 quantisation
  (`quantize`, `dequantize`, `dot_query`).
- `tests/`: one integration-test program, `tests/main.rs`, which includes
  thirteen files as modules (`avx512_hamming_conformance.rs`, `bit_field_vectors.rs`,
  `float_simhash_batch.rs`, `float_vec_ops_vectors.rs`, `hamming_nn_conformance_vector.rs`,
  `hamming_nn_tie_break.rs`, `hkdf_vectors.rs`, `int8_vec_vectors.rs`,
  `pbkdf2_vectors.rs`, `kernel_conformance.rs`, `kernel_telemetry_tests.rs`, `sha256_sweep.rs`,
  `sha256_vectors.rs`). The tests that
  set or read the process-wide telemetry sink share one lock,
  `tests/serial/mod.rs`. The AVX-512 hardware test
  (`avx512_vpopcntdq_conformance_on_canonical_vectors`) is `#[ignore]`d and
  runs only with `--ignored` on an AVX-512 VPOPCNTDQ host; unit and
  conformance tests live in each `src/` module's `#[cfg(test)] mod tests`.
- `Cargo.toml`: depends on `substrate-types` and `intellectus-lib`;
  feature `simd-nightly` enables `kernel_simd`.

Naming differs by port convention (Swift `PortableKernel.kernelForCurrentPlatform()`
/ Rust `PortableKernel::for_current_platform()`; Swift `ScalarKernel()` /
Rust `ScalarKernel::new()`); the *results* are bit-for-bit identical
(SPEC § 7, I-7). NEON / Metal are Apple-platform-only backends with no
Rust counterpart; the Rust port covers aarch64 through `SimdKernel`.

## § 2: Public types

### `SubstrateKernel` protocol

The dispatch surface. SPEC § 5.1.

**Swift:**

```swift
public protocol SubstrateKernel: Sendable {
    var kind: KernelKind { get }
    func popcount64(_ x: UInt64) -> Int
    func hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int
    func orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256
    func hammingTopK(probe: Fingerprint256, candidates: [Fingerprint256],
                     k: Int) -> [(index: Int, distance: Int)]
    func simhashCompute(subhashes: [UInt64],
                        families: [HyperplaneFamily]) -> Fingerprint256
    // Batched variants (default impls loop over the pair-at-a-time ops):
    func hammingDistanceBatch(probe: Fingerprint256,
                              candidates: [Fingerprint256]) -> [Int]
    func simhashBlockBatch(inputs: [[UInt64]], family: HyperplaneFamily) -> [UInt64]
    func orReduceBatch(batches: [[Fingerprint256]]) -> [Fingerprint256]
    func countFold256(_ fingerprints: [Fingerprint256]) -> CountVector256
    func countFoldBatch(batches: [[Fingerprint256]]) -> [CountVector256]
    // Float-input SimHash projection (SPEC § 5.4):
    func floatSimHashProject(vector: [Float],
                             planes: FloatSimHashPlanes) -> Fingerprint256
    // Batch form (SPEC § 5.4): one Fingerprint256 per vector, in input order.
    // Each non-empty vector must have planes.dim components (a mismatch is a
    // precondition failure); an empty vector projects to .zero. SimdKernel
    // overrides this method; the single-vector form is not overridden. The
    // crossover constant (4) is internal to the module, not public API.
    func floatSimHashProjectBatch(vectors: [[Float]],
                                  planes: FloatSimHashPlanes) -> [Fingerprint256]
}

public enum KernelKind: String, Sendable {
    case scalar, simd, neon, metal, avx512, avx2
}
```

**Rust:**

```rust
pub trait SubstrateKernel: Send + Sync {
    fn kind(&self) -> KernelKind { KernelKind::Scalar }   // default
    fn popcount64(&self, x: u64) -> u32;
    fn hamming_distance_256(&self, a: &Fingerprint256, b: &Fingerprint256) -> u32;
    fn or_reduce_256(&self, fingerprints: &[Fingerprint256]) -> Fingerprint256;
    fn hamming_top_k(&self, probe: &Fingerprint256, candidates: &[Fingerprint256],
                     k: usize) -> Vec<(usize, u32)>;
    fn simhash_block(&self, input: &[u64], family: &HyperplaneFamily) -> u64;
    // batched variants with default impls — write into caller-supplied
    // output slices (no allocation on the hot path):
    fn hamming_distance_batch(&self, probe: &Fingerprint256,
                              candidates: &[Fingerprint256], out: &mut [u32]);
    fn simhash_block_batch(&self, inputs: &[&[u64]],
                           family: &HyperplaneFamily, out: &mut [u64]);
    fn or_reduce_batch(&self, batches: &[&[Fingerprint256]],
                       out: &mut [Fingerprint256]);
    fn count_fold_256(&self, fingerprints: &[Fingerprint256]) -> CountVector256;
    fn count_fold_batch(&self, batches: &[&[Fingerprint256]],
                        out: &mut [CountVector256]);
    fn float_simhash_project(&self, vector: &[f32],
                             planes: &FloatSimHashPlanes) -> Fingerprint256;
    // Batch form (SPEC § 5.4). out.len() must equal vectors.len(); a mismatch
    // panics. Results are written in input order. SimdKernel overrides it under
    // simd-nightly; the default maps the single-vector method. The crossover is
    // `pub const FLOAT_SIMHASH_BATCH_CROSSOVER: usize = 4` (kernel_simd.rs): below
    // that many vectors SimdKernel stays per-vector. The spec figure is not
    // measured by any benchmark in this crate.
    fn float_simhash_project_batch(&self, vectors: &[&[f32]],
                                   planes: &FloatSimHashPlanes,
                                   out: &mut [Fingerprint256]);
}

pub enum KernelKind { Scalar, Simd, Neon, Avx512, Avx2 }   // no Bnns/Metal (Apple-only)
```

Note the SimHash port idiom: Swift's `simhashCompute(subhashes:families:)`
takes all four block subhashes and returns the composed 256-bit
fingerprint; the Rust `simhash_block(input, family)` signs a single
block (`u64`) and the caller composes the four blocks. Results are
bit-identical.

### `ScalarKernel`

The canonical reference. SPEC § 5.2.

**Swift:**

```swift
public struct ScalarKernel: SubstrateKernel {
    public init()
    public var kind: KernelKind { .scalar }
    // protocol methods implemented in pure Swift, no intrinsics
}
```

**Rust:**

```rust
pub struct ScalarKernel;
impl ScalarKernel { pub fn new() -> Self { Self } }
impl SubstrateKernel for ScalarKernel { /* pure Rust */ }
```

### `SimdKernel`, `NeonKernel`, `MetalKernel`

Hardware-optimized backends. SPEC § 5.3.

**Swift:**

```swift
public struct SimdKernel: SubstrateKernel { public init(); /* impl */ }
public struct NeonKernel: SubstrateKernel { public init(); /* impl */ }
public struct MetalKernel: SubstrateKernel {
    /// Dreaming-daemon batch scale (~100K rows). Pool RAM cost at this
    /// size: 100K × 32 B (candidates) + 100K × 4 B (distances) + ~80 B
    /// overhead ≈ 3.6 MB — trivial for the kernel instance lifetime.
    public static let defaultMaxN: Int = 100_000
    /// Returns nil when Metal is unavailable (headless CI, virtualised
    /// environment); `PortableKernel.kernel(of: .metal)` then returns
    /// `ScalarKernel`.
    public init?(maxN: Int = MetalKernel.defaultMaxN)
    /* remaining protocol methods */
}
```

**Rust:** `SimdKernel` (`src/kernel_simd.rs`, compiled only with feature
`simd-nightly`; without it `of_kind(KernelKind::Simd)` returns
`ScalarKernel`) and `Avx512HammingKernel` (below). NEON / Metal are
Swift-specific Apple-platform backends by design.

```rust
pub struct SimdKernel;
impl SimdKernel { pub fn new() -> Self }
impl Default for SimdKernel { /* Self::new() */ }
impl SubstrateKernel for SimdKernel { /* portable SIMD via std::simd */ }
```

### `Avx512HammingKernel` (Rust only)

AVX-512 VPOPCNTQ backend for the Hamming ops. SPEC § 5.3. Compiled on
`x86_64` only (`src/kernel_avx512.rs`). Explicit-only: the dispatcher
`PortableKernel::of_kind(KernelKind::Avx512)` returns it only when
`has_avx512_vpopcntdq()` confirms avx512f + avx512vpopcntdq; otherwise it
returns `ScalarKernel`. `for_current_platform()` never returns it.
The selection predicates `is_available(Avx512)` and `is_admitted(Avx512)`
remain false, fixed per build, because AVX-512 is explicit-only. No Swift
counterpart: `kernel(of: .avx512)` always returns `ScalarKernel`.

```rust
pub struct Avx512HammingKernel;
impl Avx512HammingKernel {
    pub fn new() -> Self;
    /// CPUID check: true when the CPU has avx512f + avx512vpopcntdq.
    pub fn has_avx512_vpopcntdq() -> bool;
}
impl Default for Avx512HammingKernel { /* Self::new() */ }
impl SubstrateKernel for Avx512HammingKernel {
    fn kind(&self) -> KernelKind;            // KernelKind::Avx512
    fn popcount64(&self, x: u64) -> u32;
    fn hamming_distance_256(&self, a: &Fingerprint256, b: &Fingerprint256) -> u32;
    fn hamming_distance_batch(&self, probe: &Fingerprint256,
                              candidates: &[Fingerprint256], out: &mut [u32]);
    fn hamming_top_k(&self, probe: &Fingerprint256, candidates: &[Fingerprint256],
                     k: usize) -> Vec<(usize, u32)>;
    fn or_reduce_256(&self, fingerprints: &[Fingerprint256]) -> Fingerprint256;
    fn simhash_block(&self, input: &[u64], family: &HyperplaneFamily) -> u64;
    // remaining trait methods use the trait defaults
}
```

`hamming_distance_256` (`rust/src/kernel_avx512.rs:369-378`, guard at
`:370`) and `hamming_distance_batch` (`:390-409`, guard at `:396`) call
`has_avx512_vpopcntdq()` before any AVX-512 intrinsic and take the
scalar path when it returns false. `hamming_top_k` (`:426-458`) has no
guard of its own: it computes every distance through
`self.hamming_distance_batch` (`:434`), which applies the guard, then
selects the top K with the scalar heap and tie-break. Output is bit-identical to
`ScalarKernel` on either path. These guards keep direct `new()` construction
safe on x86_64 without the features; the dispatcher returns `ScalarKernel`
on those hosts and on every non-x86_64 host.

`kind()` (`:352`) always returns `Avx512` on this struct. For a dispatcher
result that label means the AVX-512 Hamming path is live; direct instances
retain it even on their guarded scalar path. It labels the Hamming family
only: `or_reduce_256` (`:462-464`) and `simhash_block` (`:467-469`) remain
scalar, and other non-Hamming operations use the trait defaults.

### `PortableKernel`

Selection / dispatch entry. SPEC § 5.3.

**Swift:**

```swift
public enum PortableKernel {
    /// Walks the runtime selection list (Metal, NEON, SIMD, Scalar) and returns the
    /// first kind that is both available and admitted on this host, or `ScalarKernel`
    /// when none is. On arm64 this is `SimdKernel`; elsewhere `ScalarKernel`. Metal and
    /// NEON are listed but never admitted, so the default path never chooses them.
    /// Emits `substrate.kernel.backend_selected` via IntellectusLib
    /// when monitoring is enabled; no-op when disabled. (SPEC § 5.3, § 8)
    public static func kernelForCurrentPlatform() -> SubstrateKernel
    /// Select a specific kernel kind (testing / forced selection).
    /// Does NOT emit telemetry — conformance harness selector only.
    public static func kernel(of kind: KernelKind) -> SubstrateKernel
    /// Returns whether the two kernels' `hammingTopK` results agree: same
    /// length, and the same index and distance at each position. Returns false
    /// on any difference. No other operation is compared. Does not assert; the
    /// caller decides what a false result means.
    public static func topKAgrees(_ lhs: SubstrateKernel,
                                  _ rhs: SubstrateKernel,
                                  probe: Fingerprint256,
                                  candidates: [Fingerprint256],
                                  k: Int) -> Bool
    /// Compile-time architecture tag for telemetry.
    /// "arm64" / "x86_64" / "other". (SPEC § 8.1)
    /// Internal (module) visibility, not public API.
    static let currentArchTag: String
}
```

**Rust** (`PortableKernel` is a namespace struct, not free functions):

```rust
impl PortableKernel {
    /// Emits `substrate.kernel.backend_selected` via the report! macro
    /// when monitoring is enabled; single atomic load when disabled. (SPEC § 8)
    pub fn for_current_platform() -> Box<dyn SubstrateKernel>;
    pub fn of_kind(kind: KernelKind) -> Box<dyn SubstrateKernel>;
    /// Returns whether the two kernels' top-K agree: true when `lhs` and
    /// `rhs` return the same `hamming_top_k` result for this probe and
    /// candidate set. Only the top-K path is compared. This function does
    /// not assert; callers decide what a disagreement means.
    pub fn top_k_agrees(lhs: &dyn SubstrateKernel,
                        rhs: &dyn SubstrateKernel,
                        probe: &Fingerprint256,
                        candidates: &[Fingerprint256],
                        k: usize) -> bool;
    /// Compile-time architecture tag for telemetry.
    /// "aarch64" / "x86_64" / "other". (SPEC § 8.1)
    pub fn current_arch_tag() -> &'static str;
}
```

### `BitField`

Parametric bit-field write/read. SPEC § 5.5.

**Swift:**

```swift
public enum BitField {
    public static func extractField(_ bitmap: Int64, shift: Int, width: Int) -> Int64
    public static func writeField(_ value: Int64, into bitmap: Int64,
                                  shift: Int, width: Int) -> Int64
    public static func maskedEquals(_ bitmap: Int64, mask: Int64, expected: Int64) -> Bool
    public static func extractFlag(_ bitmap: Int64, bit: Int) -> Bool
    public static func writeFlag(_ flag: Bool, into bitmap: Int64, bit: Int) -> Int64
    public static func popcount(_ value: Int64) -> Int
    public static func hammingDistance(_ a: Int64, _ b: Int64) -> Int
    public static func xorFold<S: Sequence>(_ values: S) -> Int64 where S.Element == Int64
}
```

**Rust** (`src/bit_field.rs`, module free functions):

```rust
pub fn extract_field(bitmap: i64, shift: u32, width: u32) -> i64;
pub fn write_field(value: i64, into_bitmap: i64, shift: u32, width: u32) -> i64;
pub fn masked_equals(bitmap: i64, mask: i64, expected: i64) -> bool;
pub fn extract_flag(bitmap: i64, bit: u32) -> bool;
pub fn write_flag(flag: bool, into_bitmap: i64, bit: u32) -> i64;
pub fn popcount(value: i64) -> i32;
pub fn hamming_distance(a: i64, b: i64) -> i32;
pub fn xor_fold<I: IntoIterator<Item = i64>>(values: I) -> i64;
```

### `SHA256`

SHA-256 primitive. SPEC § 5.6. The Swift implementation reads full 64-byte
blocks in place from the input through an unsafe buffer and copies only the
padded tail into a private buffer. This is a speed change only: the output is unchanged.

**Swift:**

```swift
public enum SHA256 {
    public static func hash(_ bytes: [UInt8]) -> [UInt8]    // 32-byte digest
}
```

**Rust** (`src/sha256.rs`, module free function):

```rust
pub fn hash(bytes: &[u8]) -> [u8; 32];
```

### `GrantHKDF`

RFC 5869 HKDF-SHA256 key derivation and RFC 2104 HMAC-SHA256 over the
in-repo SHA-256. SPEC § 5.10. Used for grant scope-key derivation.

**Swift:**

```swift
public enum GrantHKDF {
    public static func deriveKey(
        inputKeyMaterial: [UInt8],
        salt: String,
        info: [UInt8],
        outputByteCount: Int
    ) -> [UInt8]

    public static func deriveKey(inputKeyMaterial: [UInt8], salt: [UInt8], info: [UInt8], outputByteCount: Int) -> [UInt8]
}
```

**Rust** (`src/hkdf.rs`, `src/hkdf/`, module free functions):

```rust
pub fn derive_key(ikm: &[u8], salt: &str, info: &[u8], output_byte_count: usize) -> Vec<u8>;

pub fn derive_key_with_byte_salt(ikm: &[u8], salt: &[u8], info: &[u8], output_byte_count: usize) -> Vec<u8>;

/// RFC 2104 HMAC-SHA256 over the in-repo SHA-256. Building block for
/// KeyedCommitment (SubstrateLib the node-integrity contract §17).
pub fn hmac(key: &[u8], data: &[u8]) -> [u8; 32];
```

The byte form uses the salt bytes as the extract key unchanged; the string
form is the byte form over `utf8(salt)` (SPEC § 5.10).

`hmac` computes RFC 2104 HMAC-SHA256 using the in-repo SHA-256
primitive. It is the building block for the keyed-commitment API
in SubstrateLib (the node-integrity contract §17). The function was promoted from
package-internal to public to support this use.

**Swift** (additional on `GrantHKDF`):

```swift
public enum GrantHKDF {
    // ... deriveKey as above ...

    /// RFC 2104 HMAC-SHA256 over the in-repo SHA-256.
    public static func hmac(key: [UInt8], data: [UInt8]) -> [UInt8]
}
```

### `PBKDF2`

RFC 8018 PBKDF2-HMAC-SHA256 password-based key derivation over
`GrantHKDF.hmac` / `hkdf::hmac`. SPEC § 5.11.

**Swift:**

```swift
public enum PBKDF2 {
    public static func deriveKey(
        password: [UInt8],
        salt: [UInt8],
        iterations: UInt32,
        outputByteCount: Int
    ) -> [UInt8]?
}
```

**Rust** (`src/pbkdf2.rs`, module free function):

```rust
pub fn derive_key(
    password: &[u8],
    salt: &[u8],
    iterations: u32,
    output_byte_count: usize,
) -> Option<Vec<u8>>;
```

Both return exactly the requested number of bytes, or `nil` / `None`,
before allocating, when `iterations` is 0, the output length is 0 (Swift: 0
or negative), or the output length exceeds 137,438,953,440 bytes
((2^32 − 1) × 32, RFC 8018 §5.2 step 1). The returned key is caller-owned
and not wiped by this module; `password` and `salt` are not wiped.

### `HammingNN`

Hamming nearest-neighbor. SPEC § 5.7.

**Swift:**

```swift
public struct HammingNNHit: Hashable, Sendable {
    public let rowID: UUID
    public let distance: Int
    public init(rowID: UUID, distance: Int)
}

public enum HammingNN {
    // `candidates` iterates (rowID, fingerprint) pairs; `blocks`
    // defaults to all four for full-256-bit distance.
    public static func topK<S: Sequence>(
        anchor: Fingerprint256,
        candidates: S,
        k: Int,
        blocks: BlockMask = .all
    ) -> [HammingNNHit] where S.Element == (UUID, Fingerprint256)
}
```

**Rust** (`src/hamming_nn.rs`, module free function):

```rust
pub struct HammingNNHit { pub row_id: u128, pub distance: u32 }
pub fn top_k<I>(
    anchor: &Fingerprint256,
    candidates: I,
    k: usize,
    blocks: u8,
) -> Vec<HammingNNHit>
where I: IntoIterator<Item = (u128, Fingerprint256)>;
```

### `FloatVecOps`

Scalar IEEE-754 float-vector operations. The canonical reference every
backend must match bit for bit. SPEC § 5.8.

**Swift:**

```swift
public enum FloatVecOps {
    /// Euclidean (L2) norm. Returns 0.0 for empty input.
    public static func l2Norm(_ v: [Float]) -> Float
    /// L2-normalise; returns the zero vector unchanged (zero-norm passthrough).
    public static func l2Normalize(_ v: [Float]) -> [Float]
    /// Dot product. Precondition: a.count == b.count (precondition failure otherwise).
    public static func dot(_ a: [Float], _ b: [Float]) -> Float
    /// Cosine similarity for L2-normalised inputs. Precondition: equal lengths;
    /// Debug asserts |norm − 1.0| < 1e-5. For unit vectors equals dot(a, b).
    public static func cosine(_ a: [Float], _ b: [Float]) -> Float
}
```

**Rust** (`src/float_vec_ops.rs`, module free functions):

```rust
pub fn l2_norm(v: &[f32]) -> f32;
/// Takes ownership; returns the normalised vector (zero-vector passthrough).
pub fn l2_normalize(v: Vec<f32>) -> Vec<f32>;
/// Panics (release + debug) on dimension mismatch via assert_eq!.
pub fn dot(a: &[f32], b: &[f32]) -> f32;
/// Panics on dimension mismatch; debug_assert! on non-unit input norms.
pub fn cosine(a: &[f32], b: &[f32]) -> f32;
```

Bit-identity contract: Swift and Rust use identical IEEE-754 scalar
accumulation order (no fused ops, no BLAS). The Rust `l2_normalize`
uses `1.0 / norm_sq.sqrt()` explicitly (not `.recip()`) to guarantee
the same bit pattern as Swift's `1.0 / normSq.squareRoot()`.

**Swift/Rust idiom difference:** Rust `l2_normalize` takes `Vec<f32>`
by value and returns the normalised `Vec<f32>` (in-place mutation of
the owned buffer); Swift takes and returns `[Float]` by value
(copy-on-write).

**Panic behavior difference:** Rust `dot` and `cosine` use `assert_eq!`
(panics in both debug and release builds on dimension mismatch); Swift
`dot` and `cosine` use `precondition` (same behavior: panics in both
builds). Both are intentional: silent truncation via `zip` is worse
than a panic.

### `Int8Vec`

Symmetric per-vector absmax int8 quantisation for encoder span vectors.
SPEC § 5.9. Conformance-gated on the shared fixture
`packages/kits/SynapseKit/Tests/Fixtures/encoder/int8_vectors.json`.

**Swift** (`Int8Vec.swift`, `public enum Int8Vec`):

```swift
/// Quantise v to int8 with a per-vector scale.
/// Returns (q, scale); q.count == v.count.
/// Zero vector returns all zeros with scale == 1.
public static func quantize(_ v: [Float]) -> (q: [Int8], scale: Float)

/// Reconstruct the approximate float32 vector: q_i × scale.
public static func dequantize(_ q: [Int8], scale: Float) -> [Float]

/// Similarity between a float32 query u (unit norm) and a stored
/// quantised vector: (Σ u_i × q_i) × scale.
/// Precondition: u.count == q.count.
public static func dotQuery(_ u: [Float], q: [Int8], scale: Float) -> Float
```

**Rust** (`src/int8_vec.rs`, module free functions):

```rust
/// Returns (q, scale); q.len() == v.len(). Mirrors Swift Int8Vec.quantize.
pub fn quantize(v: &[f32]) -> (Vec<i8>, f32);
/// Mirrors Swift Int8Vec.dequantize.
pub fn dequantize(q: &[i8], scale: f32) -> Vec<f32>;
/// Panics on dimension mismatch (assert_eq!). Mirrors Swift Int8Vec.dotQuery.
pub fn dot_query(u: &[f32], q: &[i8], scale: f32) -> f32;
```

**Bit-identity contract:** `quantize` and `scale` are bit-for-bit
identical across ports on the shared conformance fixture. `dotQuery` /
`dot_query` agree within 1e-5 (float32 accumulation order is identical;
SPEC § 5.9 documents the exact operation sequence).

**Naming idiom:** Swift `dotQuery` / Rust `dot_query`, standard camelCase
vs snake_case port idiom. Swift `quantize` and Rust `quantize` share the
same spelling (no camelCase conversion needed for this name).

## § 3: Public functions

All operations on this package are methods on the `SubstrateKernel`
protocol implementations or static functions on the primitive
namespaces (`BitField`, `SHA256`, `GrantHKDF`, `PBKDF2`, `HammingNN`,
`FloatVecOps`, `Int8Vec`). No free top-level functions outside those surfaces.
(In the Rust port these namespaces are modules of free functions:
`bit_field::`, `sha256::`, `hkdf::`, `pbkdf2::`, `hamming_nn::`, `float_vec_ops::`,
`int8_vec::`)

## § 4: Errors

The package raises no errors on its public surface. Inputs that
would produce errors are rejected at the SubstrateTypes layer before
reaching a kernel call. `PBKDF2.deriveKey` / `pbkdf2::derive_key`
returns `nil` / `None` when the iteration count is 0 or the output
length is not positive or is over (2^32 - 1) × 32 bytes (SPEC § 5.11); that is not
an error raised.

## § 5: Conformance test entry points

- **Swift:** `Tests/SubstrateKernelTests/`
  - `PortableKernelTests.swift`: every backend × every operation
    × shared vectors (dispatcher, conformance, count-fold, top-K)
  - `KernelSelectionTests.swift`: the priority list, the `selectKind` walk,
    the `isAvailable` and `isAdmitted` predicate for each kind, and
    `kernelForCurrentPlatform` (suite `PortableKernel runtime selection`)
  - `BitFieldTests.swift`: round-trip vectors, K-4 preservation
  - `SHA256Tests.swift`: NIST FIPS 180-4 vectors, the RFC 6234 vectors the
    byte API can express (cases 1, 2, 3, 4, 6, 8, 10 and randomtest; cases 5,
    7 and 9 use bit-length messages), the audit content-ID preimage vector,
    and the `secureZero` wipe helper
  - `SHA256SweepTests.swift`: SHA-256 length sweep over every message length
    0 to 200 against pinned digests, a 3,890,000-byte input, and an env-gated
    debug timing (`SK_SHA_BENCH=1`) that asserts digests only
  - `HKDFTests.swift`: RFC 5869 A.1, A.2 and A.3 vectors, RFC 4231 HMAC
    vectors (TC1, TC2, TC6), the cross-port grant scope-key vector, the
    byte-salt `deriveKey` on RFC 5869 A.1, A.2 and A.3 OKM (A.3 with an empty
    salt), and string form equals byte form over `utf8(salt)`
  - `PBKDF2Tests.swift`: RFC 7914 §11 vector 1, the `"password"` / `"salt"`
    vectors at c = 1, 2 and 4096, the 40-byte two-block truncation vector,
    and the zero-iteration, zero-length, over-limit and negative-length
    `nil` cases (9 `@Test`s)
  - `MetalKernelConcurrencyTests.swift`: serial and concurrent pooled
    `MetalKernel` calls on one instance match `ScalarKernel`
  - `MetalShaderDriftTests.swift`: the embedded Metal shader matches the
    canonical `.metal` file (enabled only when that file is found)
  - `NeonHamming256Tests.swift`: NEON Hamming distances, including 256,
    are not wrapped
  - `HammingNNTests.swift`: top-1 self-match, ascending-distance order
  - `HammingNNTopKTieBreakTests.swift`: rowID-ascending tie-break,
    determinism, distance-then-rowID ordering
  - `HammingNNConformanceVectorTests.swift`: `HammingNN.topK` on the harness
    `hamming_nn` fixture, and the CRC-32 of the serialized hits against the
    stored `output_crc32`
  - `FloatVecOpsTests.swift`: `l2Norm` / `l2Normalize` / `dot` /
    `cosine` vectors and bit-identity canonicals
  - `FloatSimHashBatchTests.swift`: `floatSimHashProjectBatch` against the
    canonical table on every kernel, and `SimdKernel` batch equal to scalar
    per vector for selected batch sizes and dimensions
  - `Int8VecTests.swift`: zero vector, ±127 anchor, half-tie rounding,
    scale-after-loop `dotQuery`
  - `KernelTelemetryTests.swift`: `substrate.kernel.backend_selected`
    gate off / on, arch tag, math unaffected by telemetry
  - `SubstrateKernelTests.swift`: package smoke tests on `ScalarKernel`
  - `GlobalTestLock.swift` is a shared test helper, not a suite.
- **Swift, integration group:** `Tests/Integration/SubstrateKernelIntegrationTests/`
  - `PBKDF2Vector2Tests.swift`: RFC 7914 §11 vector 2 (c = 80000), in the
    integration group because it takes seconds in a Debug build
- **Rust:** one test program, `tests/main.rs`, with thirteen modules:
  `avx512_hamming_conformance`, `bit_field_vectors`, `float_simhash_batch`,
  `float_vec_ops_vectors`, `hamming_nn_conformance_vector`, `hamming_nn_tie_break`,
  `hkdf_vectors`, `int8_vec_vectors`, `pbkdf2_vectors`, `kernel_conformance`, `kernel_telemetry_tests`,
  `sha256_sweep` and `sha256_vectors`. `hkdf_vectors` carries
  `derive_key_string_salt_matches_byte_salt_over_utf8`. `pbkdf2_vectors` carries the 9 PBKDF2
  tests in the unit group, RFC 7914 vector 2 included; `src/pbkdf2_tests.rs`
  adds 2 block-index unit tests. The AVX-512 hardware test is `#[ignore]`d.
  The telemetry-sink tests share the lock in `tests/serial/mod.rs`.
  Plus per-module `#[cfg(test)] mod tests` blocks.

## § 6: Examples

```swift
import SubstrateTypes
import SubstrateKernel

// Dispatch the best available kernel for the device.
let kernel = PortableKernel.kernelForCurrentPlatform()
let a = Fingerprint256(block0: 0x1, block1: 0, block2: 0, block3: 0)
let b = Fingerprint256(block0: 0xff, block1: 0, block2: 0, block3: 0)
let d = kernel.hammingDistance256(a, b)

// Force-select the scalar reference (testing).
let scalar = PortableKernel.kernel(of: .scalar)
let dScalar = scalar.hammingDistance256(a, b)
assert(d == dScalar, "I-7 conformance: every backend matches scalar")

// BitField operation: write the state field (bits 0-5) of a
// drawer's adjective bitmap.
let priorAdj: Int64 = 0x0000_0000_0000_0040  // bit 6 set
let nextAdj = BitField.writeField(33, into: priorAdj, shift: 0, width: 6)
let stateField = BitField.extractField(nextAdj, shift: 0, width: 6)
assert(stateField == 33)

// SHA-256 over an audit-event payload (32-byte digest).
let payload = Array("capture|<rowId>|<hlc>".utf8)
let id = SHA256.hash(payload)

// Hamming nearest neighbor over a (rowID, fingerprint) candidate set.
let q = Fingerprint256.zero
let candidates: [(UUID, Fingerprint256)] = [(UUID(), a), (UUID(), b), (UUID(), q)]
let hits = HammingNN.topK(anchor: q, candidates: candidates, k: 2)
// hits[0] is the exact self-match (distance == 0)
```

```rust
use substrate_types::Fingerprint256;
use substrate_kernel::{PortableKernel, bit_field, sha256};

let kernel = PortableKernel::for_current_platform();
let a = Fingerprint256::new(0x1, 0, 0, 0);
let b = Fingerprint256::new(0xff, 0, 0, 0);
let d = kernel.hamming_distance_256(&a, &b);

let prior_adj: i64 = 0x0000_0000_0000_0040;
let next_adj = bit_field::write_field(33, prior_adj, 0, 6);
let state_field = bit_field::extract_field(next_adj, 0, 6);
assert_eq!(state_field, 33);

let id = sha256::hash(b"capture|<rowId>|<hlc>");
```

## Swift/Rust Concordance

Map of the package's TOP-LEVEL public surface in both ports, with the
defining `file:line` cited for each symbol. One row per public concept.

Naming idiom across the table: Swift `CamelCase` methods / Rust
`snake_case`; Swift namespaced `enum`/`struct` of static functions
vs Rust free functions in a `mod` (e.g. Swift `BitField.extractField`
/ Rust `bit_field::extract_field`). These are intentional port-idiom
differences; the two ports remain behaviorally equivalent.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Port |
|---|---|---|---|---|---|---|
| Kernel dispatch contract | `SubstrateKernel` protocol: `PortableKernel.swift:46` | `SubstrateKernel` trait: `rust/src/kernel.rs:21` | public / `pub` | Swift `protocol: Sendable` / Rust `trait: Send + Sync`; Swift `Int` returns, Rust `u32`; Swift `simhashCompute(subhashes:families:) -> Fingerprint256` (4-block) / Rust `simhash_block(input,family) -> u64` (single block, caller composes 4): sanctioned idiom split | `PortableKernelConformanceTests` "every host-reachable backend matches the scalar reference bit-for-bit": `PortableKernelTests.swift:251` / Rust per-module `#[cfg(test)] mod tests` in `kernel.rs:501` | Both ports |
| Kernel kind tag | `KernelKind` enum: `PortableKernel.swift:300` | `KernelKind` enum: `rust/src/kernel.rs:272` | public / `pub` | Swift `String`-raw cases `scalar/simd/neon/metal/avx512/avx2`; Rust cases `Scalar/Simd/Neon/Avx512/Avx2` (no `Metal`: Apple-only backend with no Rust kernel). Case-name idiom lowercase vs CamelCase. Rust adds `parse`/`as_str` string round-trip; Swift uses raw value | `PortableKernelDispatcherTests` "of_kind(.scalar)…" / "of_kind(.simd)…" / "for_current_platform picks SIMD on arm64": `PortableKernelTests.swift:88,93,104` / Rust `of_kind_scalar_returns_scalar` `kernel.rs:515` and `of_kind_simd_returns_simd_when_feature_enabled` `kernel.rs:522` | Both ports |
| Scalar reference kernel | `ScalarKernel` struct: `PortableKernel.swift:240` | `ScalarKernel` struct: `rust/src/kernel.rs:198` (`new:201`) | public / `pub` | Swift `init()` / Rust `new()` + `Default`. The canonical oracle both ports gate against | `PortableKernelConformanceTests` (scalar is the oracle): `PortableKernelTests.swift:251`; Rust conformance `#[cfg(test)] mod tests` in `kernel.rs:501` | Both ports |
| Portable SIMD kernel | `SimdKernel` struct: `PortableKernel-SIMD.swift:28` | `SimdKernel` struct: `rust/src/kernel_simd.rs:60` | public / `pub` | Swift `import simd` (always built) / Rust gated behind `simd-nightly` Cargo feature (`#![cfg(feature = "simd-nightly")]`; without it `of_kind(Simd)` returns `ScalarKernel`); both compile to NEON on aarch64. Behavior byte-identical to scalar | `PortableKernelCountFoldTests` "SIMD count-fold matches scalar…" / `PortableKernelDispatcherTests` "of_kind(.simd)…": `PortableKernelTests.swift:161,93` / Rust `simd_count_fold_matches_scalar_across_sizes` `kernel_simd.rs:564`; the in-crate top-K test (`simd_hamming_top_k_matches_scalar_across_n_and_k`, `kernel_simd.rs:628`) and the batched SimHash test (`simd_simhash_block_batch_matches_scalar_across_batch_sizes`, `kernel_simd.rs:682`) compare `SimdKernel` with `ScalarKernel`; the batch float SimHash comparison is in the batch row below | Both ports |
| Kernel selection / dispatch entry | `PortableKernel` enum (namespace): `PortableKernel.swift:309` | `PortableKernel` struct (namespace): `rust/src/kernel.rs:369` | public / `pub` | Swift `enum` of `static func`s: `kernelForCurrentPlatform()`, `kernel(of:)`, `topKAgrees(_:_:probe:candidates:k:)`; Rust `struct` with assoc fns `for_current_platform() -> Box<dyn …>`, `of_kind(KernelKind) -> Box<dyn …>`, `top_k_agrees`, `current_arch_tag`. Swift returns `SubstrateKernel` existential / Rust `Box<dyn SubstrateKernel>`: sanctioned port idiom. Selection walks a priority list (Swift `selectionPriority`, `PortableKernel.swift:316`; Rust `SELECTION_PRIORITY`, `kernel.rs:321`) and keeps the first kind that is available and admitted. Swift checks admission before availability; Rust checks availability before admission; both predicates are pure, so the result is the same (SPEC § 5.3). Swift `currentArchTag` is internal; Rust `current_arch_tag()` is `pub` | `PortableKernelDispatcherTests` "for_current_platform picks SIMD on arm64, scalar elsewhere": `PortableKernelTests.swift:104` / Rust `for_current_platform_picks_simd_on_aarch64_with_feature` `kernel.rs:533`; selection list and predicates: Swift `KernelSelectionTests.swift` (suite `PortableKernel runtime selection`, 20 `@Test`s); Rust `kernel.rs:783-861` (`select_kind`, `selection_priority`, `is_available`, `is_admitted`) and `for_current_platform_kind_equals_selector_over_real_predicates` at `kernel.rs:875` | Both ports |
| AVX-512 Hamming kernel backend | none (Swift `kernel(of: .avx512)` returns `ScalarKernel`) | `Avx512HammingKernel` struct: `rust/src/kernel_avx512.rs:319` (`new:324`, `has_avx512_vpopcntdq:338-341`) | `pub` (x86_64 builds only) | Rust only. Overrides `kind`, `popcount64`, `hamming_distance_256`, `hamming_distance_batch`, `hamming_top_k`, `or_reduce_256`, `simhash_block`; other trait methods use defaults. Explicit `of_kind(Avx512)` returns it only on x86_64 with avx512f + avx512vpopcntdq, otherwise ScalarKernel; `for_current_platform()` never selects it. A dispatcher result tagged Avx512 means the Hamming path is live, not the scalar SimHash/OR-reduce ops. Direct construction retains CPUID-guarded, scalar-identical execution without the features | Swift `avx512KindOnlyWhenHammingPathIsLive`: `KernelSelectionTests.swift:174` / Rust `tests/avx512_hamming_conformance.rs` (`avx512_kind_only_when_hamming_path_is_live:91`, `for_current_platform_never_selects_avx512:75`, `of_kind_avx512_canonical_vectors_scalar_identical_on_this_host:141` (every host), `avx512_x86_only::cpuid_guard_prevents_intrinsics_without_feature:232` (direct construction), and the `#[ignore]`d hardware test `avx512_vpopcntdq_conformance_on_canonical_vectors:175`) + direct unit tests in `kernel_avx512.rs:484` | Rust backend only; dispatch tests in both ports |
| Parametric bit-field primitive | `BitField` enum (namespace): `BitField.swift:41` | `bit_field` module: `rust/src/bit_field.rs` (free fns: `extract_field:51`, `write_field:75`, `masked_equals:108`, `extract_flag:119`, `write_flag:130`, `popcount:145`, `hamming_distance:152`, `xor_fold:162`) | public / `pub` | Swift namespaced `static func` (`extractField`/`writeField`/`maskedEquals`/`extractFlag`/`writeFlag`/`popcount`/`hammingDistance`/`xorFold`) vs Rust free fns in a `mod`; Swift `Int`/`Int64` & labeled args, Rust `i64`/`u32` & positional: sanctioned idiom. `writeField(_ value:into:…)` arg-order matches Rust `write_field(value, into_bitmap, …)`. Note: the Rust counterpart is a module of free fns, not a `pub` type, so the concept is anchored on the Swift `BitField` enum | `BitFieldTests` round-trip/extract/write vectors: `BitFieldTests.swift:12` (suite `BitField`, 15 `@Test`s) / Rust `#[cfg(test)] mod tests` in `bit_field.rs:171` (14 tests, including the cookbook §2.3 layout round-trip) | Both ports |
| SHA-256 primitive | `SHA256` enum (namespace): `SHA256.swift:21` | `sha256` module: `rust/src/sha256.rs` (free fn `hash:33`) | public / `pub` | Swift `SHA256.hash(_ bytes:[UInt8]) -> [UInt8]` (32) / Rust `sha256::hash(&[u8]) -> [u8; 32]`. FIPS 180-4, dependency-free, byte-identical. Swift namespaced enum vs Rust module of free fns: sanctioned idiom; concept anchored on Swift `SHA256` enum. Intermediate buffers are wiped before return: Swift wipes the padded tail, the message schedule and the hash state (`secureZero`, `SHA256.swift:204-210`, called from the `defer` at `SHA256.swift:68-72`); Rust wipes the padded message, the message schedule and the hash state (`secure_zero`, `sha256.rs:141-148`); working variables are not wiped, and the Rust returned digest may leave copies in dead stack frames (SPEC § 5.6) | `SHA256Tests` NIST vectors (empty / "abc" / 56-byte / 1M 'a' / 32-byte length): `SHA256Tests.swift:25` (suite `SHA256`, 7 `@Test`s; the RFC 6234 suite `SHA256 RFC 6234 test cases` is at `:157`, the audit content-ID suite `SHA256 audit content-ID vector` at `:110`, the `secureZero` suite at `:243`; 20 `@Test`s in the file) and `SHA256SweepTests.swift` (suites `SHA256 length sweep`, every length 0 to 200; `SHA256 large input`, 3,890,000 bytes; `SHA256 debug bench`, env-gated by `SK_SHA_BENCH=1`, asserts digests only) / Rust NIST `#[cfg(test)] mod tests` in `sha256.rs:150` (9 tests: the 5 NIST and length tests, padding-boundary digests for 55 and 64 bytes at `sha256.rs:201-212`, and 2 `secure_zero` wipes at `sha256.rs:223,231`; Swift has three `secureZero` wipes in suite `secureZero wipe helper`, `[UInt8]`, `[UInt32]` and empty, at `SHA256Tests.swift:243`; the Swift length sweep covers the same padding boundaries) + `rust/tests/sha256_vectors.rs` (12 tests: two SHA-256 vectors for SubstrateTypes sentinel domain tags, the audit content-ID preimage and pinned digest, and RFC 6234 cases 1, 2, 3, 4, 6, 8, 10 and randomtest) + `rust/tests/sha256_sweep.rs` (2 tests: the length sweep over 0 to 200, and the 3,890,000-byte digest) | Both ports |
| HKDF-SHA256 key derivation and HMAC-SHA256 | `GrantHKDF` enum (namespace): `GrantHKDF.swift:33` (`deriveKey` String salt `GrantHKDF+DeriveKey.swift:4`, `deriveKey` byte salt `GrantHKDF+DeriveKeyByteSalt.swift:2`, `hmac` `GrantHKDF+HMAC.swift:15`) | `hkdf` module: `rust/src/hkdf.rs` (free fns `derive_key` `hkdf/derive_key.rs:5`, `derive_key_with_byte_salt` `hkdf/derive_key_with_byte_salt.rs:5`, `hmac` `hkdf/hmac.rs:23`) | public / `pub` | Swift `GrantHKDF.deriveKey(inputKeyMaterial:salt:info:outputByteCount:) -> [UInt8]` / Rust `hkdf::derive_key(ikm,salt,info,output_byte_count) -> Vec<u8>`; Swift `deriveKey(…salt: [UInt8]…)` / Rust `hkdf::derive_key_with_byte_salt(ikm,salt: &[u8],info,output_byte_count)`; the string form calls it over `utf8(salt)`; Swift `GrantHKDF.hmac(key:data:) -> [UInt8]` / Rust `hkdf::hmac(key,data) -> [u8; 32]`. RFC 5869 / RFC 2104 over the in-repo SHA-256, byte-identical Apple Silicon ↔ Linux (grant scope-key derivation, keyed commitments). Swift namespaced enum vs Rust module: sanctioned idiom; concept anchored on Swift `GrantHKDF` enum. Secret intermediates (the PRK, every T(n), the hashed key for a key over 64 bytes, and the HMAC key block, ipad, opad, inner input, outer input and inner digest) are wiped before return. The expand accumulator is the returned key, so it is not wiped on the path that returns it (Swift: exact-length case; Rust: always); Swift's prefix path copies out and wipes the original. Caller-owned inputs and the returned key are not wiped by this module. SPEC § 5.10 | Cross-port grant-domain vector: Rust `rust/src/hkdf/tests.rs::grant_hkdf_scope_key_vector` (`:148`, expected digest `fd2331…` at `:155`) ↔ Swift `HKDFTests` `grantDomainScopeKeyVector`: `HKDFTests.swift:132` (expected digest at `:147`). RFC 5869 A.1, A.2 and A.3 and RFC 4231 TC1, TC2 and TC6 are tested in both ports. Swift `HKDFTests.swift`: A1_prk `:40`, A1_okm `:51`, A2_prk `:70`, A2_okm `:81`, A3_okm `:96`, tc1 `:155`, tc2 `:166`, tc6 `:177`, deriveKeyByteSaltRFC5869Vectors `:195`, deriveKeyStringSaltMatchesByteSaltOverUTF8 `:211`. Rust `rust/src/hkdf/tests.rs`: `hmac_sha256_rfc4231_tc1` `:20`, `_tc2` `:34`, `_tc6` `:49`, a1_prk `:63`, a1_okm `:75`, a2_prk `:99`, a2_okm `:111`, a3_okm `:127`, derive_key_with_byte_salt_rfc5869_vectors `:161`; `rust/tests/hkdf_vectors.rs`: derive_key_string_salt_matches_byte_salt_over_utf8 `:23`. The A.2 vector uses an 80-byte info; no vector is derived from CryptoKit | Both ports |
| PBKDF2-HMAC-SHA256 key derivation | `PBKDF2` enum (namespace): `PBKDF2.swift:39` (`deriveKey:60`; limit `maxOutputByteCount:42`) | `pbkdf2` module: `rust/src/pbkdf2.rs` (free fn `derive_key:40`; limit `MAX_OUTPUT_BYTE_COUNT:20`) | public / `pub` | Swift `PBKDF2.deriveKey(password:salt:iterations:outputByteCount:) -> [UInt8]?` / Rust `pbkdf2::derive_key(password,salt,iterations,output_byte_count) -> Option<Vec<u8>>`. Swift `UInt32`/`Int` vs Rust `u32`/`usize`: port idiom. RFC 8018 §5.2 over `GrantHKDF.hmac` / `hkdf::hmac`, byte-identical Apple Silicon ↔ Linux. Swift namespaced enum vs Rust module: sanctioned idiom; concept anchored on Swift `PBKDF2` enum. `nil` / `None`, before allocating, for zero iterations, a zero length (Swift: zero or negative) or a length over (2^32 − 1) × 32 bytes (`PBKDF2.swift:66-68`; `pbkdf2.rs:47-52`); an invalid value returns no key instead of trapping, unlike HKDF's overlong length. Every U, every T and the block input are wiped; the accumulator is the returned key (Swift: exact-length case; Rust: always); Swift's prefix path copies out and wipes the original, Rust wipes the bytes past the length before truncation; the Rust wipe covers named bindings only. Caller-owned inputs and the returned key are not wiped by this module. SPEC § 5.11 | Swift `PBKDF2Tests` (suite `PBKDF2-HMAC-SHA256 RFC 8018 conformance`, `PBKDF2Tests.swift:5`, 9 `@Test`s): rfc7914_vector1 `:12`, c1_dk32 `:23`, c2_dk32 `:32`, c4096_dk32 `:41`, long_c4096_dk40 `:50`, zero_iterations `:60`, zero_output_length `:68`, over_rfc_limit `:76`, negative_output_length `:84` (Swift only); integration group `PBKDF2Vector2Tests.swift:8` (suite `PBKDF2-HMAC-SHA256 RFC 7914 vector 2 (integration group)`), rfc7914_vector2 c = 80000 `:15`. Rust `rust/tests/pbkdf2_vectors.rs` (9 tests, unit group): rfc7914_vector1 `:8`, rfc7914_vector2 `:17`, c1_dk32 `:26`, c2_dk32 `:32`, c4096_dk32 `:38`, long_c4096_dk40 `:44`, zero_iterations `:59`, zero_output_length `:64`, over_rfc_limit `:70` (64-bit targets only); plus 2 block-index unit tests in `rust/src/pbkdf2_tests.rs` (private helper; no Swift twin). No negative-length twin: a `usize` cannot be negative. Expected values are literals, cross-checked against Python `hashlib.pbkdf2_hmac` | Both ports |
| Hamming-NN top-K search | `HammingNN` enum (namespace): `HammingNN.swift:52` | `hamming_nn` module: `rust/src/hamming_nn.rs` (free fn `top_k:72`) | public / `pub` | Swift `HammingNN.topK(anchor:candidates:k:blocks:) -> [HammingNNHit]` / Rust `hamming_nn::top_k(anchor,candidates,k,blocks) -> Vec<HammingNNHit>`. Swift `blocks: BlockMask` / Rust `blocks: u8` bitmask: same block semantics, type idiom. Concept anchored on Swift `HammingNN` enum | `HammingNNTests` "top-1 finds the exact self-match" / "top-K returns hits sorted by ascending distance": `HammingNNTests.swift:14,29` (suite `:11`); `HammingNNTopKTieBreakTests.swift:22` (suite `:13`) / Rust `top_one_finds_self`, `top_k_returns_sorted_ascending` in `hamming_nn.rs:155,170` | Both ports |
| Hamming-NN hit record | `HammingNNHit` struct: `HammingNN.swift:34` | `HammingNNHit` struct: `rust/src/hamming_nn.rs:36` | public / `pub` | Swift `rowID: UUID` + `distance: Int` (`Hashable, Sendable`) / Rust `row_id: u128` + `distance: u32` (`Ord`/`PartialOrd` for heap+sort). UUID ↔ u128 and Int ↔ u32 are sanctioned port idioms; tie-break is rowID/row_id ascending in both (UUID string order and u128 order agree on conformance IDs) | `HammingNNTopKTieBreakTests` "equal-distance hits return in rowID-ascending order" (`HammingNNTopKTieBreakTests.swift:22`) / Rust `top_k_returns_sorted_ascending` (`hamming_nn.rs:170`) | Both ports |
| NEON kernel backend | `NeonKernel` struct: `PortableKernel-NEON.swift:26` | none: `import simd` Apple-Silicon NEON lane (no `pub` Rust kernel; Rust covers aarch64 via `SimdKernel` under `simd-nightly`; Rust `of_kind(Neon)` returns `ScalarKernel`) | public / none | Rust: none, Apple-Silicon `import simd` platform binding; the Rust port's aarch64 NEON path is `SimdKernel`, not a distinct `NeonKernel`. No separate cross-port contract type. Swift `toBytes` uses `loadUnaligned` because `Fingerprint256` is 8-byte aligned (`PortableKernel-NEON.swift:48-50`); `horizontalSum` widens to `SIMD32<UInt16>` before the wrapped sum, so a distance of 256 does not wrap to 0 (`:68-69`) | `PortableKernelConformanceTests` "every host-reachable backend matches the scalar reference": `PortableKernelTests.swift:251` (Swift-only host); Hamming-256 regression suite `NeonHamming256Tests.swift` | Apple-only |
| Metal GPU kernel backend | `MetalKernel` struct: `PortableKernel-Metal.swift:100`; `defaultMaxN: Int = 100_000`: `:117`; `init?(maxN: Int = MetalKernel.defaultMaxN)`: `:124` | none: Apple `Metal` framework (`#if canImport(Metal)`, `init?` since GPU may be unavailable) | public / none | Rust: none, Apple platform binding (Metal is an Apple-only GPU system framework; the Rust port uses scalar + portable SIMD). `defaultMaxN` sets the persistent buffer-pool ceiling (dreaming-daemon batch scale, ~3.6 MB overhead); callers may pass a smaller `maxN` to cap pool RAM. `kernel(of: .metal)` returns `ScalarKernel` when `MetalKernel()` is nil. Pool use is serialized by an `NSLock` (`PortableKernel-Metal.swift:57`), held across encode, commit, wait and readback in `dispatchWithPool` (`:220-221`), so pooled calls on one `MetalKernel` run one at a time; the `@unchecked Sendable` conformance rests on that lock | `PortableKernelConformanceTests` "every host-reachable backend matches the scalar reference": `PortableKernelTests.swift:251` (Swift-only host); concurrency suite `MetalKernelConcurrencyTests.swift`; shader drift `MetalShaderDriftTests.swift` | Apple-only |
| Float-input SimHash projection (protocol op) | `SubstrateKernel.floatSimHashProject(vector:planes:)`: requirement `PortableKernel.swift:122`, protocol-extension default `PortableKernel.swift:188-235` | `SubstrateKernel::float_simhash_project(&self, vector, planes)`: `rust/src/kernel.rs:120` (fn `:120-168`, default impl in trait) | public / `pub` (protocol/trait method with default impl) | Swift `floatSimHashProject(vector:[Float], planes:FloatSimHashPlanes) -> Fingerprint256` / Rust `float_simhash_project(&self, vector:&[f32], planes:&FloatSimHashPlanes) -> Fingerprint256`. Both: bit k set ⟺ ⟨vector, plane_k⟩ > 0 over 256 hyperplanes. Planes passed as data (no RNG in kernel). dim mismatch panics/preconditions in both. No backend overrides the single-vector default; `SimdKernel` overrides the batch method (SPEC § 5.4) | Swift `floatSimHashProjectValidDimIsDeterministic`: `PortableKernelTests.swift:282-300` / Rust `float_simhash_project_valid_dim_is_deterministic` + `float_simhash_project_dim_mismatch_panics`: `kernel.rs:674,695` | Both ports |
| Float-input SimHash batch projection (protocol op) | `SubstrateKernel.floatSimHashProjectBatch(vectors:planes:)`: requirement `PortableKernel.swift:128`; protocol-extension default `PortableKernel.swift:158-161` (maps the single-vector method over the vectors); `SimdKernel` override `PortableKernel-SIMD.swift:222` (crossover guard `:224`); `floatSimHashBatchCrossover = 4` at `PortableKernel-SIMD.swift:208` (internal) | `SubstrateKernel::float_simhash_project_batch(&self, vectors: &[&[f32]], planes, out: &mut [Fingerprint256])`: trait default `rust/src/kernel.rs:181-195` (`assert_eq!` on the lengths, then a per-vector loop); `SimdKernel` override `rust/src/kernel_simd.rs:420-447` (crossover check `:426`); `pub const FLOAT_SIMHASH_BATCH_CROSSOVER: usize = 4` at `kernel_simd.rs:83`, under `simd-nightly` | public / `pub` (protocol/trait method with default impl) | Swift `floatSimHashProjectBatch(vectors: [[Float]], planes: FloatSimHashPlanes) -> [Fingerprint256]` / Rust `float_simhash_project_batch(&self, vectors: &[&[f32]], planes: &FloatSimHashPlanes, out: &mut [Fingerprint256])`, which writes into a caller-owned `out`. Bit identity: each lane adds ±vector[i] in coordinate order and the sign test is strict `> 0`, so the SIMD override equals the per-vector scalar result. The crossover of 4 is the spec figure; no benchmark in this package measures it (SPEC § 5.4). Callers: SubstrateML's `projectBatch` / `project_batch` call the op; nothing above SubstrateML calls those yet (SUBSTRATEML_SPEC § 5.10); provider wiring is measured 1.2 work (ruling R-151) | `FloatSimHashBatchTests` suite `floatSimHashProjectBatch` (`FloatSimHashBatchTests.swift:129`, 5 `@Test`s: generator self-check `:132`, scalar table `:142`, batch table on every kernel `:155`, `SimdKernel` batch equal to `ScalarKernel` per vector for selected sizes and dimensions `:179`, empty-vector slot `:211`) / Rust `tests/float_simhash_batch.rs` (6 tests: `generator_matches_contract_check_values:94`, `scalar_single_projection_matches_table_for_every_row:108`, `batch_over_canonical_vectors_matches_table_on_every_kernel:163`, `batch_matches_scalar_per_vector_bit_for_bit_over_sizes_and_dims:185`, `batch_empty_vector_element_yields_zero_in_that_slot:223`, `batch_out_length_mismatch_panics:248`) | Both ports |
| Scalar float-vector operations | `FloatVecOps` enum (namespace): `FloatVecOps.swift:61` | `float_vec_ops` module: `rust/src/float_vec_ops.rs` (free fns: `l2_norm:55`, `l2_normalize:85`, `dot:115`, `cosine:144`) | public / `pub` | Swift `FloatVecOps.l2Norm`, `.l2Normalize`, `.dot`, `.cosine` (static funcs) / Rust `float_vec_ops::l2_norm`, `l2_normalize`, `dot`, `cosine` (free fns). IEEE-754 scalar loop, bit-identical cross-port. Rust `l2_normalize` takes `Vec<f32>` owned / Swift takes `[Float]` by value: sanctioned port idiom. Rust uses `1.0 / sqrt` (not `.recip()`) to match Swift's bit pattern. Panic on dim mismatch in release builds in both (`precondition`/`assert_eq!`) | Swift `FloatVecOpsTests`: `FloatVecOpsTests.swift:19` (16 `@Test`s) / Rust `#[cfg(test)] mod tests` in `float_vec_ops.rs:166` (18 tests: l2_norm/l2_normalize/dot/cosine, bit-identity canonicals, dimension-mismatch panics) | Both ports |
| Symmetric int8 quantisation | `Int8Vec` enum (namespace): `Int8Vec.swift:42` (`quantize:56`, `dequantize:78`, `dotQuery:93`) | `int8_vec` module: `rust/src/int8_vec.rs` (free fns: `quantize:44`, `dequantize:68`, `dot_query:78`) | public / `pub` | Swift `Int8Vec.quantize(_ v:[Float]) -> (q:[Int8], scale:Float)` / Rust `int8_vec::quantize(v:&[f32]) -> (Vec<i8>, f32)`. Swift `Int8Vec.dequantize(_ q:[Int8], scale:Float) -> [Float]` / Rust `int8_vec::dequantize(q:&[i8], scale:f32) -> Vec<f32>`. Swift `Int8Vec.dotQuery(_ u:[Float], q:[Int8], scale:Float) -> Float` / Rust `int8_vec::dot_query(u:&[f32], q:&[i8], scale:f32) -> f32`. Symmetric ±127 absmax policy: scale = max\|v\|/127, q = clamp(round-half-away(v/scale), −127, 127), dot = Σ u_i q_i × scale. Bit-for-bit identical on shared conformance fixture `SynapseKit/Tests/Fixtures/encoder/int8_vectors.json`; `dotQuery` within 1e-5. Panic on dim mismatch (`precondition`/`assert_eq!`). Named `dotQuery` (Swift) / `dot_query` (Rust): standard camelCase vs snake_case port idiom | `Int8VecTests`: `Int8VecTests.swift:18` (suite `Int8Vec`, 4 `@Test`s) / Rust `#[cfg(test)] mod tests` in `int8_vec.rs:96` (4 tests: zero vector, ±127 anchor, half-tie rounding, dot-after-loop scale) + `SynapseKitTests/Int8VecConformanceTests.swift` (shared fixture gate) | Both ports |

### Concordance notes

- **Apple-platform backends.** `MetalKernel` and `NeonKernel`
  (`import simd` Apple-Silicon lane) are Apple platform bindings with no
  distinct Rust kernel type: the Rust port covers aarch64 through
  `SimdKernel` under the `simd-nightly` feature plus the scalar fallback.
  They carry "Apple-only" rows in the table above. There is no
  `BnnsKernel`: measurement showed BNNS slower than `SimdKernel` on every
  op, and its BNNSGraph matmul path crashes on macOS 26.5.
