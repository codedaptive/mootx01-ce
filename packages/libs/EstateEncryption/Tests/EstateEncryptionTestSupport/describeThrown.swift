/// A printable form of what `thrownBy` (or another call wrapper) returned, for a failure message.
/// `ifNone` is the whole text printed when nothing was thrown; a caller whose wrapper means
/// something more specific by "returned" passes its own.
public func describeThrown(_ thrown: (any Error)?, ifNone: String = "no error (the call returned)") -> String {
    thrown.map { String(describing: $0) } ?? ifNone
}
