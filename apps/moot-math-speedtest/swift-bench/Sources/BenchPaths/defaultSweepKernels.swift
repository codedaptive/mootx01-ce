// BenchPaths/defaultSweepKernels.swift
//
// The kernel list stress-test and topk-bench sweep when the command line names
// no kernel. It lives in the BenchPaths library so both executables share one
// definition of the default sweep.

import Harness
import GeniusLocusReference

/// The kernels a bench run sweeps when `--kernel` is absent (stress-test also
/// lands here on `--all`): the entries of `KernelRegistry.available()` whose kind
/// is `scalar` or `simd`, in the registry's order.
///
/// `neon` and `metal` are left out of the default (ruling S-31) so that a default
/// Swift run writes the same kernel set as a default Rust run, whose registry
/// holds `scalar` and `simd` (`scalar` alone in a Rust build without
/// `simd-nightly`). SPEC § 7 C-3 joins the two ports' files cell by cell, which
/// needs that shared set. Both kernels stay measurable: an explicit
/// `--kernel neon` or `--kernel metal` does not pass through this filter and asks
/// the dispatcher for the named kernel directly.
///
/// - Returns: the default sweep, `scalar` then `simd` on every Swift build.
public func defaultSweepKernels() -> [KernelKind] {
    KernelRegistry.available().filter { $0 == .scalar || $0 == .simd }
}
