/// Runs an array may carry before `isFragmented` can say yes. A handful of
/// runs costs a scan nothing, and a small array is cheap to leave alone, so the
/// floor keeps tiny and few-model arrays from compacting at all.
public let kModelRunFloor: Int = 64
