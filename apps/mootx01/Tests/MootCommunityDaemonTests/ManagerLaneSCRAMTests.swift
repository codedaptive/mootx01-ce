import Foundation
import Testing
@testable import MootCommunityDaemon

#if canImport(CommonCrypto)
@Suite("ManagerLane SCRAM")
struct ManagerLaneSCRAMTests {
    @Test func rfc7677Vector() throws {
        let salt = try #require(Data(base64Encoded: "W22ZaJ0SNY7soEsUEjb6gQ=="))
        let salted = try #require(ManagerLaneKDF.derive(password: Data("pencil".utf8), salt: salt, iterations: 4096))
        let keys = try #require(ManagerLaneSCRAM.keys(saltedPassword: salted))
        let auth = Data("n=user,r=rOprNGfwEbeRWgbNEkqO,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096,c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0".utf8)
        let proof = try #require(ManagerLaneSCRAM.clientProof(clientKey: keys.clientKey, storedKey: keys.storedKey, authMessage: auth))
        #expect(proof.base64EncodedString() == "dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ=")
        #expect(ManagerLaneSCRAM.serverSignature(serverKey: keys.serverKey, authMessage: auth)?.base64EncodedString() == "6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=")
        #expect(ManagerLaneSCRAM.verifyProof(proof, storedKey: keys.storedKey, authMessage: auth))
        var corrupted = proof
        corrupted[0] ^= 1
        #expect(!ManagerLaneSCRAM.verifyProof(corrupted, storedKey: keys.storedKey, authMessage: auth))
        #expect(!ManagerLaneSCRAM.verifyProof(Data(), storedKey: keys.storedKey, authMessage: auth))
    }
}
#endif
