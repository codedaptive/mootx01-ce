// EstatePIDMarker.swift
import Foundation

/// A pid marker file a host-owned estate carries while it is served: the path
/// and the exact bytes to write there. The caller decides both, so the host
/// stays ignorant of what the file means to the tools that read it.
public struct EstatePIDMarker: Sendable, Equatable {
    /// Where the marker is written.
    public let url: URL
    /// The exact text written to `url`.
    public let contents: String

    /// Creates a marker description.
    public init(url: URL, contents: String) {
        self.url = url
        self.contents = contents
    }
}
