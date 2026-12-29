// P11SeededEstate.swift
// The estate P11FactEnumerationTests seeds from P11FactFixture, with its
// store URL, the fixture and each entry's source drawer ID.

import Foundation
@testable import LocusKit

struct P11SeededEstate {
    let estate: Estate
    let url: URL
    let fixture: P11FactFixture
    let sourceIDs: [String: String]
}
