// AriaResident+RedactConnectionPassword.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

extension AriaResident {
    /// Masks the password in a connection string, so a `--mount` argument can be
    /// named on a log line (S-223).
    ///
    /// The rule: find the first `=` or `://` in the text, whichever starts
    /// first. With neither, the text is returned unchanged. Otherwise the text
    /// is kept up to and including that marker and `***` is appended in place of
    /// everything after it, even when nothing follows the marker.
    ///
    /// The guarantee: nothing after the first `=` or `://` survives. A libpq
    /// connection string can carry a password only after one of the two
    /// markers: in keyword form it is a key's value, after that key's `=`
    /// (`password`, `sslpassword` or any other key), and in URL form
    /// (`postgres://`, `jdbc:postgresql://`) it follows the `://`. Every such
    /// spot lies at or after the first marker, so every password is masked,
    /// whatever its quoting, escaping or percent-encoding. A plain catalog name
    /// holds neither marker and is shown as given. Over-masking is accepted:
    /// hosts, database names, options and paths after the first marker are
    /// masked along with any password.
    ///
    /// The scan runs over Unicode scalars, not `Character`s, so a marker that a
    /// following combining mark joins into one `Character` is still found. It
    /// matches the ASCII markers found by the Rust twin's UTF-8 string searches
    /// (`redact_connection_password` in `rust/src/runtime.rs`); both ports pass
    /// the same numbered vectors.
    static func redactConnectionPassword(_ text: String) -> String {
        let scalars = Array(text.unicodeScalars)
        for (offset, scalar) in scalars.enumerated() {
            let markerEnd: Int
            if scalar == "=" {
                markerEnd = offset + 1
            } else if scalar == ":", scalars.dropFirst(offset + 1).starts(with: ["/", "/"]) {
                markerEnd = offset + 3
            } else {
                continue
            }
            var redacted = String.UnicodeScalarView()
            redacted.append(contentsOf: scalars[..<markerEnd])
            redacted.append(contentsOf: "***".unicodeScalars)
            return String(redacted)
        }
        return text
    }
}
