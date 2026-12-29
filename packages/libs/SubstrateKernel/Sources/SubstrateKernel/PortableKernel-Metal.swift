// PortableKernel-Metal.swift
//
// Metal-backed kernel implementation. hammingDistanceBatch dispatches the
// `hamming_distance_kernel` compute shader (source embedded below). The
// canonical shader source is
// docs/validation/substrate_math_performance/metal/glref-metal-hamming_nn.metal.
// Conformance is checked by the Swift conformance harness in
// docs/validation/substrate_math_performance/test-harness/swift/
// (validate-vectors --kernel metal).
//
// Cost model per call:
//   - Pooled path (N <= maxN): anchor, candidates, mask, count, and distance
//     buffers are preallocated. Per call, only the command buffer and encoder
//     are created.
//   - Fresh path (N > maxN): all buffers are allocated per call.
//   - Buffers use MTLStorageModeShared.
//   - Each dispatch has a fixed overhead (command buffer, encoder, pipeline
//     binding, waitUntilCompleted), so per-pair dispatch is not used. See
//     hammingDistance256.
//
// One-time setup costs are paid at kernel construction:
//   - MTLDevice (the default GPU)
//   - MTLCommandQueue (reusable across calls)
//   - MTLLibrary (compiled from the embedded shader source)
//   - MTLComputePipelineState (compiled from the kernel function)
//
// These are cached in the kernel instance alongside a `MetalBufferPool`.
// Calls with N <= maxN reuse the pool's buffers.
//
// The file is compiled only under `#if canImport(Metal)`.
//
// Kept whole (over 150 lines): the dispatch paths read the fileprivate `MetalBufferPool` and the private
// device, queue and pipeline, and the embedded shader source stays in this file as written.

import Foundation
#if canImport(Metal)
import Metal
import SubstrateTypes
#endif

#if canImport(Metal)

/// Persistent buffer pool for MetalKernel. Allocates anchor,
/// candidate, mask, count, and distance buffers once, at
/// construction, sized for up to `maxN` candidates. Calls with
/// N <= maxN copy their inputs into these buffers.
///
/// All buffers use `MTLStorageModeShared`.
///
/// Thread safety: the buffers are shared mutable state. Each pooled call
/// writes the anchor, candidate, and count buffers, dispatches, and reads the
/// distance buffer back. Every one of those steps runs while `lock` is held,
/// taken by `MetalKernel.dispatchWithPool` for the whole call. That lock is
/// what makes `@unchecked Sendable` true: without it, two concurrent calls
/// overwrite each other's inputs and read each other's distances. Any new use
/// of these buffers must also hold `lock`.
fileprivate final class MetalBufferPool: @unchecked Sendable {
    /// Serializes every use of the buffers below. Held across encode, commit,
    /// wait, and readback, so pooled calls on one `MetalKernel` run one at a time.
    let lock = NSLock()
    let anchorBuf: MTLBuffer
    let candBuf:   MTLBuffer
    let maskBuf:   MTLBuffer
    let countBuf:  MTLBuffer
    let distBuf:   MTLBuffer
    let maxN:      Int

    init?(device: MTLDevice, maxN: Int) {
        let fpSize = MemoryLayout<Fingerprint256>.size  // 32
        precondition(fpSize == 32, "Fingerprint256 must be 32 bytes")
        precondition(maxN > 0, "maxN must be positive")

        guard let a = device.makeBuffer(length: fpSize,
                                        options: .storageModeShared),
              let c = device.makeBuffer(length: fpSize * maxN,
                                        options: .storageModeShared),
              let m = device.makeBuffer(length: MemoryLayout<UInt32>.size,
                                        options: .storageModeShared),
              let n = device.makeBuffer(length: MemoryLayout<UInt32>.size,
                                        options: .storageModeShared),
              let d = device.makeBuffer(length: MemoryLayout<UInt32>.size * maxN,
                                        options: .storageModeShared)
        else {
            return nil
        }
        self.anchorBuf = a
        self.candBuf   = c
        self.maskBuf   = m
        self.countBuf  = n
        self.distBuf   = d
        self.maxN      = maxN

        // One-time mask write: 0xF (all four blocks active).
        let maskPtr = m.contents().assumingMemoryBound(to: UInt32.self)
        maskPtr[0] = 0xF
    }
}

/// Metal-backed kernel for Hamming. Explicit overrides in this file:
/// popcount64, hammingDistanceBatch, hammingTopK (CPU heap over the batch
/// result), orReduce256, orReduceBatch, and simhashCompute.
/// hammingDistance256 is a CPU loop; a GPU dispatch per pair is not used.
public struct MetalKernel: SubstrateKernel {

    // MARK: - Cached Metal state (one-time setup per kernel instance)

    private let device: MTLDevice
    private let queue: MTLCommandQueue
    private let pipeline: MTLComputePipelineState
    /// Persistent buffer pool sized for up to `maxN` candidates.
    /// Calls with N > maxN allocate fresh buffers and skip the
    /// pool. Calls with N <= maxN reuse the pool's buffers.
    fileprivate let pool: MetalBufferPool

    /// Default max-N for the persistent buffer pool. 100K is a sizing
    /// default, not a measured workload; the dreaming-daemon batch
    /// index-build pass is the expected consumer (SUBSTRATEKERNEL_SPEC
    /// § 5.4). The pool's RAM cost at this size is 100K * 32 B
    /// (candidates) + 100K * 4 B (distances) + ~80 B (other) = ~3.6 MB.
    public static let defaultMaxN: Int = 100_000

    /// Initialize the Metal pipeline. Returns nil on any setup failure:
    /// no default device (headless CI without GPU, virtualized environment),
    /// no command queue, shader compile or function lookup, pipeline
    /// creation, or pool allocation. The selector in
    /// `PortableKernel.kernel(of:)` falls back to ScalarKernel on nil.
    public init?(maxN: Int = MetalKernel.defaultMaxN) {
        guard let dev = MTLCreateSystemDefaultDevice() else {
            return nil
        }
        guard let q = dev.makeCommandQueue() else {
            return nil
        }
        // Compile the shader from embedded source. Avoids the
        // build-time complexity of shipping a .metallib alongside
        // the harness.
        let lib: MTLLibrary
        do {
            lib = try dev.makeLibrary(source: MetalKernel.shaderSource,
                                      options: nil)
        } catch {
            return nil
        }
        guard let fn = lib.makeFunction(name: "hamming_distance_kernel") else {
            return nil
        }
        do {
            self.pipeline = try dev.makeComputePipelineState(function: fn)
        } catch {
            return nil
        }
        guard let p = MetalBufferPool(device: dev, maxN: maxN) else {
            return nil
        }
        self.device = dev
        self.queue = q
        self.pool = p
    }

    public var kind: KernelKind { .metal }

    // MARK: - popcount64 (same semantics as ScalarKernel)

    @inlinable
    public func popcount64(_ x: UInt64) -> Int {
        return x.nonzeroBitCount
    }

    // MARK: - hammingDistance256 (same semantics as ScalarKernel)
    //
    // Per-pair Metal dispatch costs ~10-30 µs of overhead (estimate, not
    // measured here), against a scalar pair that takes ~2 ns (estimate, not
    // measured here). Use the CPU loop.

    public func hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int {
        var total = 0
        for i in 0..<4 {
            total += popcount64(a.words[i] ^ b.words[i])
        }
        return total
    }

    // MARK: - hammingDistanceBatch via Metal compute

    /// Batched Hamming distance via the
    /// `hamming_distance_kernel` Metal compute shader.
    /// Dispatches one thread per candidate; each thread XORs
    /// its candidate against the anchor and popcounts the
    /// result. On unified-memory Apple Silicon, the result
    /// buffer is readable on CPU with zero copy after
    /// `waitUntilCompleted`.
    ///
    /// On any Metal failure (buffer allocation, command-buffer or
    /// encoder creation, or a command buffer that completes with an
    /// error), falls through to the scalar pair-at-a-time loop to
    /// preserve correctness.
    public func hammingDistanceBatch(probe: Fingerprint256,
                                     candidates: [Fingerprint256]) -> [Int] {
        let n = candidates.count
        if n == 0 { return [] }

        // Path A: N <= maxN, use the persistent buffer pool.
        // Path B: N > maxN, allocate fresh buffers (slow path).
        if n <= pool.maxN {
            return dispatchWithPool(probe: probe, candidates: candidates)
        } else {
            return dispatchWithFreshBuffers(probe: probe, candidates: candidates)
        }
    }

    /// Fast path: persistent buffer pool, no per-call allocation.
    /// Allocates only the command buffer and encoder. Serialized by
    /// `pool.lock`, which is held from the first write to the shared buffers
    /// until the distance buffer is read back.
    private func dispatchWithPool(probe: Fingerprint256,
                                  candidates: [Fingerprint256]) -> [Int] {
        let n = candidates.count
        let fpSize = MemoryLayout<Fingerprint256>.size

        // Released on every return path. The scalar fallbacks below run under
        // the lock as well; they touch no shared buffer, so this costs time only
        // on the failure path.
        pool.lock.lock()
        defer { pool.lock.unlock() }

        var localProbe = probe
        withUnsafeBytes(of: &localProbe) { src in
            pool.anchorBuf.contents().copyMemory(
                from: src.baseAddress!, byteCount: fpSize)
        }

        let candDst = pool.candBuf.contents().assumingMemoryBound(to: Fingerprint256.self)
        for i in 0..<n {
            candDst[i] = candidates[i]
        }

        let countPtr = pool.countBuf.contents().assumingMemoryBound(to: UInt32.self)
        countPtr[0] = UInt32(n)

        // Note: mask was written once at pool construction (0xF).

        guard let cmdBuf = queue.makeCommandBuffer(),
              let encoder = cmdBuf.makeComputeCommandEncoder() else {
            return scalarFallback(probe: probe, candidates: candidates)
        }
        encoder.setComputePipelineState(pipeline)
        encoder.setBuffer(pool.anchorBuf, offset: 0, index: 0)
        encoder.setBuffer(pool.candBuf,   offset: 0, index: 1)
        encoder.setBuffer(pool.maskBuf,   offset: 0, index: 2)
        encoder.setBuffer(pool.countBuf,  offset: 0, index: 3)
        encoder.setBuffer(pool.distBuf,   offset: 0, index: 4)

        let maxTg = pipeline.maxTotalThreadsPerThreadgroup
        let tgWidth = Swift.min(256, maxTg, Swift.max(1, n))
        let grid = MTLSize(width: n, height: 1, depth: 1)
        let tg   = MTLSize(width: tgWidth, height: 1, depth: 1)
        encoder.dispatchThreads(grid, threadsPerThreadgroup: tg)
        encoder.endEncoding()

        cmdBuf.commit()
        cmdBuf.waitUntilCompleted()

        if cmdBuf.error != nil {
            return scalarFallback(probe: probe, candidates: candidates)
        }

        let distSrc = pool.distBuf.contents().assumingMemoryBound(to: UInt32.self)
        var out = [Int]()
        out.reserveCapacity(n)
        for i in 0..<n {
            out.append(Int(distSrc[i]))
        }
        return out
    }

    /// Slow path: candidate count exceeds the persistent pool's
    /// maxN. Allocates fresh buffers for this call, so each call also
    /// pays the buffer-allocation cost.
    private func dispatchWithFreshBuffers(probe: Fingerprint256,
                                          candidates: [Fingerprint256]) -> [Int] {
        let n = candidates.count
        let fpSize = MemoryLayout<Fingerprint256>.size

        guard let anchorBuf = device.makeBuffer(length: fpSize,
                                                options: .storageModeShared) else {
            return scalarFallback(probe: probe, candidates: candidates)
        }
        var localProbe = probe
        withUnsafeBytes(of: &localProbe) { src in
            anchorBuf.contents().copyMemory(from: src.baseAddress!, byteCount: fpSize)
        }

        guard let candBuf = device.makeBuffer(length: fpSize * n,
                                              options: .storageModeShared) else {
            return scalarFallback(probe: probe, candidates: candidates)
        }
        let candDst = candBuf.contents().assumingMemoryBound(to: Fingerprint256.self)
        for i in 0..<n {
            candDst[i] = candidates[i]
        }

        var blockMask: UInt32 = 0xF
        guard let maskBuf = device.makeBuffer(bytes: &blockMask,
                                              length: MemoryLayout<UInt32>.size,
                                              options: .storageModeShared) else {
            return scalarFallback(probe: probe, candidates: candidates)
        }

        var candCount = UInt32(n)
        guard let countBuf = device.makeBuffer(bytes: &candCount,
                                               length: MemoryLayout<UInt32>.size,
                                               options: .storageModeShared) else {
            return scalarFallback(probe: probe, candidates: candidates)
        }

        let distSize = MemoryLayout<UInt32>.size * n
        guard let distBuf = device.makeBuffer(length: distSize,
                                              options: .storageModeShared) else {
            return scalarFallback(probe: probe, candidates: candidates)
        }
        memset(distBuf.contents(), 0, distSize)

        guard let cmdBuf = queue.makeCommandBuffer(),
              let encoder = cmdBuf.makeComputeCommandEncoder() else {
            return scalarFallback(probe: probe, candidates: candidates)
        }
        encoder.setComputePipelineState(pipeline)
        encoder.setBuffer(anchorBuf, offset: 0, index: 0)
        encoder.setBuffer(candBuf,   offset: 0, index: 1)
        encoder.setBuffer(maskBuf,   offset: 0, index: 2)
        encoder.setBuffer(countBuf,  offset: 0, index: 3)
        encoder.setBuffer(distBuf,   offset: 0, index: 4)

        let maxTg = pipeline.maxTotalThreadsPerThreadgroup
        let tgWidth = Swift.min(256, maxTg, Swift.max(1, n))
        let grid = MTLSize(width: n, height: 1, depth: 1)
        let tg   = MTLSize(width: tgWidth, height: 1, depth: 1)
        encoder.dispatchThreads(grid, threadsPerThreadgroup: tg)
        encoder.endEncoding()

        cmdBuf.commit()
        cmdBuf.waitUntilCompleted()

        if cmdBuf.error != nil {
            return scalarFallback(probe: probe, candidates: candidates)
        }

        let distSrc = distBuf.contents().assumingMemoryBound(to: UInt32.self)
        var out = [Int]()
        out.reserveCapacity(n)
        for i in 0..<n {
            out.append(Int(distSrc[i]))
        }
        return out
    }

    /// Top-K via Metal batched distance computation + CPU heap-of-K
    /// selection. For typical K (10–100) CPU heap selection over the
    /// result buffer is faster than a GPU reduction.
    public func hammingTopK(probe: Fingerprint256,
                            candidates: [Fingerprint256],
                            k: Int) -> [(index: Int, distance: Int)] {
        // Output ordering matches ScalarKernel exactly so the hamming_nn conformance gate passes.
        guard k > 0 else { return [] }
        let distances = hammingDistanceBatch(probe: probe, candidates: candidates)
        var heap = ScalarKernelMaxHeap()
        for (idx, dist) in distances.enumerated() {
            let scored = ScalarKernelScored(distance: dist, index: idx)
            if heap.count < k {
                heap.push(scored)
            } else if let top = heap.peek(), scored < top {
                _ = heap.pop()
                heap.push(scored)
            }
        }
        var result: [(index: Int, distance: Int)] = []
        result.reserveCapacity(heap.count)
        while let next = heap.pop() {
            result.append((index: next.index, distance: next.distance))
        }
        result.reverse()
        return result
    }

    // MARK: - OR-reduce and SimHash (same semantics as ScalarKernel)

    public func orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256 {
        var acc = Fingerprint256.zero
        for fp in fingerprints {
            acc = Fingerprint256(
                block0: acc.block0 | fp.block0,
                block1: acc.block1 | fp.block1,
                block2: acc.block2 | fp.block2,
                block3: acc.block3 | fp.block3)
        }
        return acc
    }

    public func orReduceBatch(batches: [[Fingerprint256]]) -> [Fingerprint256] {
        return batches.map { orReduce256($0) }
    }

    public func simhashCompute(subhashes: [UInt64],
                               families: [HyperplaneFamily]) -> Fingerprint256 {
        return SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: families)
    }

    // MARK: - Private: scalar fallback for Metal failure modes

    private func scalarFallback(probe: Fingerprint256,
                                candidates: [Fingerprint256]) -> [Int] {
        var out = [Int]()
        out.reserveCapacity(candidates.count)
        for cand in candidates {
            out.append(hammingDistance256(probe, cand))
        }
        return out
    }

    // MARK: - Embedded Metal shader source

    /// The `hamming_distance_kernel` compute function and its constants.
    /// Every line here appears in `glref-metal-hamming_nn.metal`, but the
    /// canonical file's header, `top_k_partial_kernel`, and
    /// `kMaxKPerThreadgroup` (used only by `top_k_partial_kernel`) are omitted.
    /// Embedded as a string so the SwiftPM build doesn't need a custom
    /// Metal-compilation step.
    ///
    /// The copy is maintained by hand. If the canonical .metal file
    /// changes, update this string to match; the conformance harness
    /// (`validate-vectors --kernel metal`) compares this kernel's output
    /// with the scalar reference.
    static let shaderSource = """
    #include <metal_stdlib>
    using namespace metal;

    constant uint kBlockMask0 = 0x1;
    constant uint kBlockMask1 = 0x2;
    constant uint kBlockMask2 = 0x4;
    constant uint kBlockMask3 = 0x8;
    constant uint kAllBlocks  = 0xF;

    struct Fingerprint256 {
        uint4 lo;
        uint4 hi;
    };

    inline uint hamming_uint4(uint4 a, uint4 b) {
        uint4 x = a ^ b;
        uint4 c = popcount(x);
        return c.x + c.y + c.z + c.w;
    }

    inline uint hamming_block(uint a_lo, uint a_hi, uint b_lo, uint b_hi) {
        return popcount(a_lo ^ b_lo) + popcount(a_hi ^ b_hi);
    }

    inline uint hamming_distance(Fingerprint256 a, Fingerprint256 b, uint block_mask) {
        if (block_mask == kAllBlocks) {
            return hamming_uint4(a.lo, b.lo) + hamming_uint4(a.hi, b.hi);
        }
        uint d = 0;
        if ((block_mask & kBlockMask0) != 0) {
            d += hamming_block(a.lo.x, a.lo.y, b.lo.x, b.lo.y);
        }
        if ((block_mask & kBlockMask1) != 0) {
            d += hamming_block(a.lo.z, a.lo.w, b.lo.z, b.lo.w);
        }
        if ((block_mask & kBlockMask2) != 0) {
            d += hamming_block(a.hi.x, a.hi.y, b.hi.x, b.hi.y);
        }
        if ((block_mask & kBlockMask3) != 0) {
            d += hamming_block(a.hi.z, a.hi.w, b.hi.z, b.hi.w);
        }
        return d;
    }

    kernel void hamming_distance_kernel(
        constant Fingerprint256 &anchor              [[buffer(0)]],
        constant Fingerprint256 *candidates          [[buffer(1)]],
        constant uint            &block_mask         [[buffer(2)]],
        constant uint            &candidate_count    [[buffer(3)]],
        device   uint            *distances          [[buffer(4)]],
        uint                      gid                [[thread_position_in_grid]])
    {
        if (gid >= candidate_count) {
            return;
        }
        Fingerprint256 cand = candidates[gid];
        distances[gid] = hamming_distance(anchor, cand, block_mask);
    }
    """
}

#endif // canImport(Metal)
