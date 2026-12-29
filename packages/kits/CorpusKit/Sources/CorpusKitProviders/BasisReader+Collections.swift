// BasisReader+Collections.swift
//
// Vector, matrix and map reads, composed from the primitive reads in
// BasisReader.swift.

import Foundation
import CorpusKit

extension BasisReader {

    /// Read a Float vector (UInt32 LE count, then each Float32).
    public mutating func readFloatArray() throws -> [Float] {
        let count = Int(try readU32())
        var out = [Float]()
        out.reserveCapacity(count)
        for _ in 0..<count { out.append(try readF32()) }
        return out
    }

    /// Read a Float matrix (UInt32 LE row count, then each row).
    public mutating func readFloatMatrix() throws -> [[Float]] {
        let rows = Int(try readU32())
        var out = [[Float]]()
        out.reserveCapacity(rows)
        for _ in 0..<rows { out.append(try readFloatArray()) }
        return out
    }

    /// Read a String→[Float] map. Entries were written in sorted key order
    /// but the reconstructed Dictionary does not depend on order.
    public mutating func readStringFloatVectorMap() throws -> [String: [Float]] {
        let count = Int(try readU32())
        var out = [String: [Float]](minimumCapacity: count)
        for _ in 0..<count {
            let key = try readString()
            let vec = try readFloatArray()
            out[key] = vec
        }
        return out
    }

    /// Read a String→Int map (term → vocabulary index).
    public mutating func readStringU32Map() throws -> [String: Int] {
        let count = Int(try readU32())
        var out = [String: Int](minimumCapacity: count)
        for _ in 0..<count {
            let key = try readString()
            let idx = Int(try readU32())
            out[key] = idx
        }
        return out
    }

    /// Read a String→Float32 map (term → scalar weight).
    public mutating func readStringF32Map() throws -> [String: Float] {
        let count = Int(try readU32())
        var out = [String: Float](minimumCapacity: count)
        for _ in 0..<count {
            let key = try readString()
            let value = try readF32()
            out[key] = value
        }
        return out
    }
}
