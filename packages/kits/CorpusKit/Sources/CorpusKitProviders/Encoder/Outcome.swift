// Outcome.swift

enum Outcome<T: Sendable>: Sendable {
    case value(T), failure(any Error), cancelled

    init(_ op: () async throws -> T) async {
        do { self = .value(try await op()) } catch { self = .failure(error) }
    }

    func get() throws -> T {
        switch self {
        case .value(let value): return value
        case .failure(let error): throw error
        case .cancelled: throw CancellationError()
        }
    }
}
