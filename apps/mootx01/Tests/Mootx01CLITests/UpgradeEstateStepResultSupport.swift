// UpgradeEstateStepResultSupport.swift
//
// The injected owner error shared by the upgrade estate step result routing and
// rendered-text suites.

enum UpgradeEstateStepResultSupport {
    enum Injected: Error, Equatable { case owner(Int) }
}
