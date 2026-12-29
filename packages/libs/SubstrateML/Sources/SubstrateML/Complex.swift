// Complex.swift
//
// Part of the FFT and rhythm analysis primitive; the overview is in FFT.swift.

import Foundation
import SubstrateTypes

// MARK: - Complex number type

/// IEEE-754 Double-precision complex number. Real and imaginary
/// parts are independent Doubles.
public struct Complex: Hashable, Sendable {
    public var real: Double
    public var imag: Double

    @inlinable
    public init(real: Double, imag: Double) {
        self.real = real
        self.imag = imag
    }

    public static let zero = Complex(real: 0, imag: 0)

    /// Magnitude `sqrt(re² + im²)`. Used for spectrum magnitude
    /// extraction per cookbook § 8.10.
    @inlinable
    public var magnitude: Double {
        return (real * real + imag * imag).squareRoot()
    }

    /// Squared magnitude, avoiding the sqrt. Useful when only
    /// relative ordering matters (e.g., argmax).
    @inlinable
    public var magnitudeSquared: Double {
        return real * real + imag * imag
    }

    @inlinable
    public static func + (a: Complex, b: Complex) -> Complex {
        return Complex(real: a.real + b.real, imag: a.imag + b.imag)
    }

    @inlinable
    public static func - (a: Complex, b: Complex) -> Complex {
        return Complex(real: a.real - b.real, imag: a.imag - b.imag)
    }

    @inlinable
    public static func * (a: Complex, b: Complex) -> Complex {
        return Complex(
            real: a.real * b.real - a.imag * b.imag,
            imag: a.real * b.imag + a.imag * b.real
        )
    }
}
