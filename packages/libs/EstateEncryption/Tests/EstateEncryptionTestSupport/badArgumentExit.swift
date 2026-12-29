/// Exit status for a usage error or a malformed key. Distinct from 1 (an export or verify
/// failure) and from a trap, so a refusal cannot be mistaken for either.
public let badArgumentExit: Int32 = 2
