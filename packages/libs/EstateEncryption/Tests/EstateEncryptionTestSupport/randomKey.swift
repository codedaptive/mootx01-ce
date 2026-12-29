import Foundation

/// 32 random bytes, the length of an install key.
public func randomKey() -> Data {
    Data((0..<32).map { _ in UInt8.random(in: .min ... .max) })
}
