import Testing
import Foundation
import ConvergenceKit

extension FederationJSONConformanceTests {
    // MARK: - SyncValueBox depth cap
    //
    // syncValueBoxMaxArrayDepth = 3. Depth-3 round-trips; depth-4 is
    // rejected on both encode and decode (DecodingError / EncodingError),
    // never a crash or accept.

    /// Helper: build a SyncValueBox nested `depth` array levels deep.
    /// The innermost array contains one Int(42) element.
    /// Uses dot-syntax so TypedValue is inferred from SyncValueBox.init's parameter type.
    private func makeNestedArray(depth: Int) -> SyncValueBox {
        var inner = SyncValueBox(.array([.int(42)]))
        for _ in 1 ..< depth {
            inner = SyncValueBox(.array([inner.asTypedValue]))
        }
        return inner
    }

    /// Depth-3 SyncValueBox.array round-trips through JSONEncoder/JSONDecoder.
    /// Depth 3 is the cap, so it must succeed.
    @Test("SyncValueBox depth-3 array round-trips encode/decode")
    func syncValueBoxArrayDepth3RoundTrips() throws {
        let v = makeNestedArray(depth: 3)
        let json = try JSONEncoder().encode(v)
        let back = try JSONDecoder().decode(SyncValueBox.self, from: json)
        // Structural check: depth-3 box survives encode→decode.
        // depth1 wraps depth2 wraps depth3 wraps int(42).
        guard case .array(let level2) = back.payload,
              let l2 = level2.first,
              case .array(let level3) = l2.payload,
              let l3 = level3.first,
              case .array(let leaves) = l3.payload,
              let leaf = leaves.first else {
            Issue.record("depth-3 structure not preserved through encode/decode")
            return
        }
        #expect(leaf.asTypedValue == .int(42))
        // Also verify re-encoding does not throw (depth cap accepts depth 3).
        let _ = try JSONEncoder().encode(back)
    }

    /// Depth-4 decode must throw DecodingError, not succeed or crash.
    @Test("SyncValueBox depth-4 array decode throws DecodingError")
    func syncValueBoxArrayDepth4DecodeRejected() throws {
        // Handcrafted depth-4 JSON: array → array → array → array → int(42)
        let json = """
        {"kind":"array","payload":[{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"int","payload":42}]}]}]}]}
        """
        #expect(throws: Error.self) {
            _ = try JSONDecoder().decode(SyncValueBox.self, from: Data(json.utf8))
        }
    }

    /// Depth-4 encode must throw EncodingError, not succeed or crash.
    @Test("SyncValueBox depth-4 array encode throws EncodingError")
    func syncValueBoxArrayDepth4EncodeRejected() throws {
        // Build depth-4 in memory via the makeNestedArray helper.
        // makeNestedArray(depth: 4) constructs entirely from TypedValue so no
        // encode path is involved during construction — the SyncValueBox is a
        // valid in-memory structure; the depth cap only fires at encode time.
        let depth4 = makeNestedArray(depth: 4)
        #expect(throws: Error.self) {
            _ = try JSONEncoder().encode(depth4)
        }
    }

    /// Cross-leg golden: depth-3 JSON produced by Rust decodes correctly in Swift.
    ///
    /// WHY structural (not byte) comparison: the golden text is serde_json's output (kind
    /// before payload), and the test compares the decoded structure, not bytes, so key order
    /// does not matter to it. The parity contract is that the same data round-trips, not
    /// that encoders produce byte-identical output.
    @Test("SyncValueBox depth-3 cross-leg golden round-trips")
    func syncValueBoxArrayDepth3CrossLegGolden() throws {
        // Exact JSON produced by Rust's serde_json for Array(Array(Array(Int(42)))).
        let golden = """
        {"kind":"array","payload":[{"kind":"array","payload":[{"kind":"array","payload":[{"kind":"int","payload":42}]}]}]}
        """
        let decoded = try JSONDecoder().decode(SyncValueBox.self, from: Data(golden.utf8))
        // Structural check: depth-3 nested array of int(42).
        guard case .array(let level2) = decoded.payload,
              let l2 = level2.first,
              case .array(let level3) = l2.payload,
              let l3 = level3.first,
              case .array(let leaves) = l3.payload,
              let leaf = leaves.first else {
            Issue.record("depth-3 cross-leg golden did not decode to expected structure")
            return
        }
        #expect(leaf.asTypedValue == .int(42))
        // Verify re-encode succeeds (depth cap accepts depth 3).
        let _ = try JSONEncoder().encode(decoded)
    }
}
