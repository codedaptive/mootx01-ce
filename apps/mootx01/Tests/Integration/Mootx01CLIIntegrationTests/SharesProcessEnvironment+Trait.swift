// SharesProcessEnvironment+Trait.swift
//
// `.sharesProcessEnvironment`, the trait spelling of `SharesProcessEnvironment`.

import Testing

extension Trait where Self == SharesProcessEnvironment {
    /// Each test case runs while no test writes the process environment.
    static var sharesProcessEnvironment: Self { SharesProcessEnvironment() }
}
