import Testing
import Foundation
import ServingLib
import ServingLibTestSupport

extension FirstPartyAuthProtocolTests {

    private func admissions(_ window: inout ReplayWindow, _ sequences: [UInt64]) -> [Bool] {
        sequences.map { window.admit($0) }
    }

    @Test("Sequence 0 is rejected outright")
    func sequenceZeroRejected() {
        var window = ReplayWindow()
        #expect(admissions(&window, [0]) == [false])
    }

    @Test("In-order sequences are admitted exactly once")
    func inOrderAdmission() {
        var window = ReplayWindow()
        #expect(admissions(&window, [1, 2, 3, 1, 2, 3])
                == [true, true, true, false, false, false])
    }

    @Test("Out-of-order arrivals inside the window are admitted, then refused")
    func outOfOrderAdmission() {
        var window = ReplayWindow()
        #expect(admissions(&window, [5, 3, 4, 3, 5])
                == [true, true, true, false, false])
    }

    @Test("The window is exactly 128 wide at both edges")
    func windowEdges() {
        var window = ReplayWindow()
        #expect(admissions(&window, [200, 200 - 127, 200 - 128, 1])
                == [true, true, false, false])
    }

    @Test("A jump of 128 or more clears the window rather than shifting stale bits in")
    func largeJumpClearsWindow() {
        var window = ReplayWindow()
        #expect(admissions(&window, [1, 1_000, 1, 999, 1_000])
                == [true, true, false, true, false])
    }

    @Test("Sequence overflow is refused rather than wrapping")
    func overflowRefused() {
        var window = ReplayWindow()
        #expect(admissions(&window, [UInt64.max]) == [true])
        #expect(window.isExhausted)
    }

    @Test("Base64url is unpadded and uses the URL alphabet")
    func base64urlShape() {
        let bytes: [UInt8] = [0xFB, 0xEF, 0xBE]
        let encoded = FirstPartyAuthProtocol.base64URLEncode(bytes)
        #expect(!encoded.contains("="))
        #expect(!encoded.contains("+"))
        #expect(!encoded.contains("/"))
        #expect(FirstPartyAuthProtocol.base64URLDecode(encoded) == bytes)
    }

    @Test("Base64url decoding refuses padded and non-alphabet input")
    func base64urlRejectsMalformed() {
        #expect(FirstPartyAuthProtocol.base64URLDecode("QUJD=") == nil)
        #expect(FirstPartyAuthProtocol.base64URLDecode("QU+D") == nil)
        #expect(FirstPartyAuthProtocol.base64URLDecode("QU/D") == nil)
        #expect(FirstPartyAuthProtocol.base64URLDecode(" QUJD") == nil)
    }

    @Test("Base64url decoding rejects aliases with non-zero pad bits")
    func base64urlRejectsNonCanonicalPadBits() {
        for bytes in [
            [UInt8](repeating: 0, count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            [UInt8](repeating: 0, count: FirstPartyAuthProtocol.macByteCount),
        ] {
            let canonical = FirstPartyAuthProtocol.base64URLEncode(bytes)
            let last = canonical.index(before: canonical.endIndex)
            var alias = canonical
            alias.replaceSubrange(last...last, with: "B")
            #expect(alias != canonical)
            #expect(Data(base64Encoded: alias.replacingOccurrences(of: "-", with: "+")
                .replacingOccurrences(of: "_", with: "/")
                + String(repeating: "=", count: (4 - alias.count % 4) % 4)) == Data(bytes))
            #expect(FirstPartyAuthProtocol.base64URLDecode(alias) == nil)
        }
    }

    @Test("The sequence header is canonical unsigned decimal only")
    func sequenceHeaderIsCanonical() {
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("1") == 1)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("18446744073709551615") == UInt64.max)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("0") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("01") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("+1") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("-1") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader(" 1") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("1 ") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("1.0") == nil)
        #expect(FirstPartyAuthProtocol.parseSequenceHeader("18446744073709551616") == nil)
    }
}
