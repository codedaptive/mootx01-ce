import Synchronization

final class LateBusyControl: Sendable {
    let target = Mutex<String?>(nil)
    let failures = Mutex<Int>(0)
    let changes = AsyncStream<Void>.makeStream(bufferingPolicy: .bufferingNewest(1))
}
