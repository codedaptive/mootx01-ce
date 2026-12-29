// BitField.swift
//
// Parametric bit-field primitives for the substrate's packed-row
// bitmap encoding. Per the centralization rule (cookbook F18), every
// kit-level bit operation routes through this module. Kits do NOT
// open-code `(bitmap >> shift) & mask` or
// `(bitmap & ~mask) | (value << shift)`. They call
// `BitField.extractField(...)` and `BitField.writeField(...)`.
//
// Rationale:
//
//   1. Centralization. When the bit-layout spec changes, one library
//      changes and every kit follows.
//
//   2. Portability. The functions are pure Int64 arithmetic with no
//      platform-specific code.
//
//   3. Single-row vs bulk. extractField, writeField, extractFlag, and
//      writeFlag are single-row operations. Bulk forms over packed-row
//      bitmaps (OR-reduce, hamming-batch) live in PortableKernel, which
//      dispatches them across backends (cookbook §4.4).
//
// Naming convention:
//
//   extractField / writeField — multi-bit fields with named width
//   extractFlag  / writeFlag  — single-bit flags
//   popcount, hammingDistance, xorFold — bulk-friendly atomics
//
// All operations are pure functions over Int64 (or [Int64]); no
// allocation, no side effects, predictable cost.
//
// Bounds: shift ∈ [0, 64), width ∈ [1, 64], shift + width ≤ 64.
// Violations trigger a precondition failure that names the offending
// parameters, so bit-position bugs surface at the call site rather
// than silently corrupting adjacent fields.

import Foundation

/// Parametric bit-field primitives. See file header for the
/// architectural rationale.
public enum BitField {
}
