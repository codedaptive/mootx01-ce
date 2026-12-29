import ServingLib

package extension ServingProfile {
    static let probe = ServingProfile(
        descriptorDomain: mootx01.descriptorDomain,
        sessionDomain: mootx01.sessionDomain,
        authDomain: mootx01.authDomain,
        serverProofDomain: mootx01.serverProofDomain,
        clientProofDomain: mootx01.clientProofDomain,
        sessionKeyDomain: mootx01.sessionKeyDomain,
        establishedDomain: mootx01.establishedDomain,
        requestDomain: mootx01.requestDomain,
        responseDomain: mootx01.responseDomain,
        authorizationScheme: mootx01.authorizationScheme,
        sequenceHeaderWireName: mootx01.sequenceHeaderWireName,
        requestMACHeaderWireName: mootx01.requestMACHeaderWireName,
        responseMACHeaderWireName: mootx01.responseMACHeaderWireName,
        keychainService: mootx01.keychainService,
        keychainAccount: mootx01.keychainAccount,
        authKeyIdentifier: mootx01.authKeyIdentifier,
        providerIdentifier: mootx01.providerIdentifier,
        serviceIdentifier: mootx01.serviceIdentifier,
        endpoint: mootx01.endpoint,
        requestPath: mootx01.requestPath,
        challengePath: mootx01.challengePath,
        establishPath: mootx01.establishPath,
        restrictRecallToExportableMethod: mootx01.restrictRecallToExportableMethod,
        hostedEstatesMethod: mootx01.hostedEstatesMethod,
        openManagerSetupWindowMethod: mootx01.openManagerSetupWindowMethod,
        productName: "probe",
        daemonStartCommand: "probe serve --http 4242"
    )
}
