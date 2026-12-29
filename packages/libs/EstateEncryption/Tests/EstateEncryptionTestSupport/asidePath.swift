// asidePath.swift
//
// Shared by the pre-encryption orphan tests (R-93).

import Foundation

/// The recovery path a refusal must name: the canonical path text with `.pre-encryption`
/// appended to it, as the check builds it.
public func asidePath(in dir: URL) -> String {
    estate(in: dir).path + ".pre-encryption"
}
