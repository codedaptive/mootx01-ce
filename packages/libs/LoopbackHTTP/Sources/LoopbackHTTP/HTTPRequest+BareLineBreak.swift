// HTTPRequest+BareLineBreak.swift
//
// The line-break rule of a request head, by byte: only CR LF ends a line, so a CR or LF
// outside a CR LF pair is refused; a CR as the last byte of a head still arriving is not,
// since its LF may be the next byte.

import Foundation

extension HTTPRequest {
    /// The first CR or LF in `head` that stands outside a CR LF pair, by position: `.bareLF`
    /// for an LF not immediately preceded by CR (an LF as the first byte is bare), `.bareCR`
    /// for a CR followed by any byte other than LF. Nil when there is none, an empty `head`
    /// included. `head` may be any `Data`, a slice with a non-zero `startIndex` included.
    ///
    /// The scan is by byte, so it judges a head that is not (yet) valid UTF-8 or is cut
    /// mid-scalar; CR and LF never occur inside a UTF-8 multibyte sequence, so on UTF-8
    /// text it agrees with a scan by Unicode scalar. It does not look for CRLF CRLF.
    ///
    /// `partial` true is for a head still arriving (every byte so far from its first): a CR
    /// as the last byte is not refused, since its LF may be the next byte. `partial` false
    /// is for a complete head: a CR as the last byte is `.bareCR`.
    public static func bareLineBreak(in head: Data, partial: Bool) -> HTTPHeadRefusal? {
        let cr: UInt8 = 0x0D
        let lf: UInt8 = 0x0A
        var previous: UInt8 = 0
        for byte in head {
            // A byte breaks the pairing when it is an LF without a CR before it, or any
            // other byte after a CR.
            if (byte == lf) != (previous == cr) {
                return byte == lf ? .bareLF : .bareCR
            }
            previous = byte
        }
        guard previous == cr else { return nil }
        return partial ? nil : .bareCR
    }
}
