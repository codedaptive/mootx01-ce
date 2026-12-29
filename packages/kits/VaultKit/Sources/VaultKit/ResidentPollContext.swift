/// The token of the vault poll running inside the current admitted cycle.
/// Its watcher callback uses the token to return counts to that poll's caller.
enum ResidentPollContext {
    @TaskLocal static var token: UInt64?
}
