// FakeUnscripted.swift
//
// The error a test fake throws for a verb no test scripted.

import Foundation

package struct FakeUnscripted: Error {
    let verb: String

    package init(verb: String) {
        self.verb = verb
    }
}
