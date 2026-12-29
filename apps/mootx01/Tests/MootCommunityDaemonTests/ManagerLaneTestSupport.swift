import Foundation
import Testing
@testable import MootCommunityDaemon

final class ManagerTestClock: @unchecked Sendable {
    private let lock = NSLock()
    private var instant = Date(timeIntervalSince1970: 1_000)
    func now() -> Date { lock.withLock { instant } }
    func advance(_ seconds: TimeInterval) { lock.withLock { instant.addTimeInterval(seconds) } }
}

final class ManagerTestRandom: @unchecked Sendable {
    private let lock = NSLock()
    private var next: UInt8 = 0
    func bytes(_ count: Int) -> [UInt8] {
        lock.withLock {
            next &+= 1
            return Array(repeating: next, count: count)
        }
    }
}

func managerTestGate(_ clock: ManagerTestClock = ManagerTestClock()) -> ManagerLaneGate {
    let random = ManagerTestRandom()
    return ManagerLaneGate(store: InMemoryManagerLaneVerifierStore(), iterations: 1,
                           clock: { clock.now() }, randomBytes: { random.bytes($0) })
}

func managerRefusal(_ operation: () async throws -> Void) async -> ManagerLaneRefusal? {
    do { try await operation(); return nil }
    catch let error as ManagerLaneRefusal { return error }
    catch { Issue.record("Unexpected error: \(error)"); return nil }
}

#if canImport(CommonCrypto)
let managerPassword = "distinctive-Manager-password-93!"
let managerSalt = Data(repeating: 7, count: 16)
let managerClientNonce = "AQEBAQEBAQEBAQEBAQEBAQEB"

func managerVerifier(_ password: String = managerPassword) throws -> ManagerLaneVerifier {
    try #require(ManagerLaneSCRAM.makeVerifier(password: password, salt: managerSalt, iterations: 1))
}

func managerSet(_ gate: ManagerLaneGate, password: String = managerPassword) async throws {
    let verifier = try managerVerifier(password)
    let code = try await gate.openSetupWindow()
    try await gate.setVerifier(code: code, salt: verifier.salt, iterations: verifier.iterations,
                               storedKey: verifier.storedKey, serverKey: verifier.serverKey)
}

func managerClientFinal(serverFirst: String, password: String = managerPassword) throws -> (String, String) {
    let parts = serverFirst.split(separator: ",").map(String.init)
    guard parts.count == 3, parts[0].hasPrefix("r="), parts[1].hasPrefix("s="), parts[2].hasPrefix("i="),
          let salt = Data(base64Encoded: String(parts[1].dropFirst(2))),
          let iterations = Int(parts[2].dropFirst(2)) else {
        throw ManagerLaneRefusal.exchangeMalformed
    }
    let salted = try #require(ManagerLaneKDF.derive(password: ManagerLaneKDF.normalize(password), salt: salt, iterations: iterations))
    let keys = try #require(ManagerLaneSCRAM.keys(saltedPassword: salted))
    let withoutProof = "c=biws,\(parts[0])"
    let auth = Data("n=,r=\(managerClientNonce),\(serverFirst),\(withoutProof)".utf8)
    let proof = try #require(ManagerLaneSCRAM.clientProof(clientKey: keys.clientKey, storedKey: keys.storedKey, authMessage: auth))
    let signature = try #require(ManagerLaneSCRAM.serverSignature(serverKey: keys.serverKey, authMessage: auth))
    return ("\(withoutProof),p=\(proof.base64EncodedString())", "v=\(signature.base64EncodedString())")
}

func managerLogin(_ gate: ManagerLaneGate) async throws -> ManagerLaneServerFinal {
    let first = try await gate.startExchange(clientFirst: "n,,n=,r=\(managerClientNonce)")
    let (final, expectedSignature) = try managerClientFinal(serverFirst: first.serverFirst)
    let result = try await gate.finishExchange(exchange: first.exchange, clientFinal: final)
    #expect(result.serverFinal == expectedSignature)
    #expect(result.expiresIn == 1800)
    return result
}
#endif
