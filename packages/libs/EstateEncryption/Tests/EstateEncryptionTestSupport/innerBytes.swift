import Foundation

/// The bytes of the file `inner` that `plantDirectory(at:)` puts inside each directory a test
/// plants. A directory that the guard or the removal leaves in place must still hold these bytes,
/// which `directoryIsIntact(_:)` checks.
public let innerBytes = Data("inner file inside a directory that must survive".utf8)
