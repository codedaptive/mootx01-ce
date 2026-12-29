// ASCII scalar-value predicates shared by the scanners, the intent-atom layer and the intent-span selection layer.

import Foundation

// MARK: - Internal ASCII helpers

/// Returns `true` if `v` is an ASCII digit (0x30–0x39).
@inline(__always)
func isASCIIDigit(_ v: UInt32) -> Bool { v >= 0x30 && v <= 0x39 }

/// Returns `true` if `v` is an ASCII uppercase letter (0x41–0x5A).
@inline(__always)
func isASCIIUpper(_ v: UInt32) -> Bool { v >= 0x41 && v <= 0x5A }

/// Returns `true` if `v` is an ASCII lowercase letter (0x61–0x7A).
@inline(__always)
func isASCIILower(_ v: UInt32) -> Bool { v >= 0x61 && v <= 0x7A }

/// Returns `true` if `v` is an ASCII letter.
@inline(__always)
func isASCIIAlpha(_ v: UInt32) -> Bool { isASCIIUpper(v) || isASCIILower(v) }

/// Returns `true` if `v` is an ASCII alphanumeric character.
@inline(__always)
func isASCIIAlnum(_ v: UInt32) -> Bool { isASCIIAlpha(v) || isASCIIDigit(v) }
