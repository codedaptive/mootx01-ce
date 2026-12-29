/// The make target that builds the binary. It is named in the missing-binary failure so the
/// failure says what to run.
/// Internal to the support target on purpose: only convertBinary.swift and missingBinaryMessage.swift in this target use it.
let buildTarget = "make build-one DIR=packages/libs/EstateEncryption"
