import MootProductIdentity
import ServingLib

extension ServingProfile {
    public static let mootx01 = ServingProfile(
        descriptorDomain: "MOOTX01-DESCRIPTOR-v1",
        sessionDomain: "MOOTX01-DAEMON-SESSION-v1",
        authDomain: "MOOTX01-AUTH-v1",
        serverProofDomain: "MOOTX01-SERVER-PROOF-v1",
        clientProofDomain: "MOOTX01-CLIENT-PROOF-v1",
        sessionKeyDomain: "MOOTX01-REQUEST-SESSION-v1",
        establishedDomain: "MOOTX01-ESTABLISHED-v1",
        requestDomain: "MOOTX01-REQUEST-v1",
        responseDomain: "MOOTX01-RESPONSE-v1",
        authorizationScheme: "Mootx01Session",
        sequenceHeaderWireName: "Mootx01-Sequence",
        requestMACHeaderWireName: "Mootx01-Request-MAC",
        responseMACHeaderWireName: "Mootx01-Response-MAC",
        keychainService: MootProductIdentity.Keychain.daemonAuthService,
        keychainAccount: "installation-root-v1",
        authKeyIdentifier: "installation-root-v1",
        providerIdentifier: MootProductIdentity.Services.managerLabel,
        serviceIdentifier: MootProductIdentity.Services.daemonLabel,
        endpoint: "http://127.0.0.1:4242/mcp/first-party",
        requestPath: "/mcp/first-party",
        challengePath: "/mcp/first-party/session/challenge",
        establishPath: "/mcp/first-party/session/establish",
        restrictRecallToExportableMethod: "mootx01/session/restrict-recall-to-exportable",
        hostedEstatesMethod: "mootx01/host/hosted-estates",
        openManagerSetupWindowMethod: "mootx01/manager/open-setup-window",
        productName: "mootx01",
        daemonStartCommand: "mootx01 serve --http 4242"
    )
}
