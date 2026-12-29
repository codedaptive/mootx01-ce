// StoredSignalReadError.swift
//
// The error a selected stored-signal read of `CorpusContentEngine` throws.

import Foundation

/// A selected read cannot attest a basis that changed while its actor awaited storage.
public enum StoredSignalReadError: Error, Sendable {
    case generationChanged
}
