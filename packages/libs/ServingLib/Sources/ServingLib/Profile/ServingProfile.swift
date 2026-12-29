public struct ServingProfile: Sendable, Equatable {
    public let descriptorDomain: String
    public let sessionDomain: String
    public let authDomain: String
    public let serverProofDomain: String
    public let clientProofDomain: String
    public let sessionKeyDomain: String
    public let establishedDomain: String
    public let requestDomain: String
    public let responseDomain: String
    public let authorizationScheme: String
    public let sequenceHeaderWireName: String
    public let requestMACHeaderWireName: String
    public let responseMACHeaderWireName: String
    public let keychainService: String
    public let keychainAccount: String
    public let authKeyIdentifier: String
    public let providerIdentifier: String
    public let serviceIdentifier: String
    public let endpoint: String
    public let requestPath: String
    public let challengePath: String
    public let establishPath: String
    public let restrictRecallToExportableMethod: String
    public let hostedEstatesMethod: String
    public let openManagerSetupWindowMethod: String
    public let productName: String
    public let daemonStartCommand: String

    public init(
        descriptorDomain: String,
        sessionDomain: String,
        authDomain: String,
        serverProofDomain: String,
        clientProofDomain: String,
        sessionKeyDomain: String,
        establishedDomain: String,
        requestDomain: String,
        responseDomain: String,
        authorizationScheme: String,
        sequenceHeaderWireName: String,
        requestMACHeaderWireName: String,
        responseMACHeaderWireName: String,
        keychainService: String,
        keychainAccount: String,
        authKeyIdentifier: String,
        providerIdentifier: String,
        serviceIdentifier: String,
        endpoint: String,
        requestPath: String,
        challengePath: String,
        establishPath: String,
        restrictRecallToExportableMethod: String,
        hostedEstatesMethod: String,
        openManagerSetupWindowMethod: String,
        productName: String,
        daemonStartCommand: String
    ) {
        self.descriptorDomain = descriptorDomain
        self.sessionDomain = sessionDomain
        self.authDomain = authDomain
        self.serverProofDomain = serverProofDomain
        self.clientProofDomain = clientProofDomain
        self.sessionKeyDomain = sessionKeyDomain
        self.establishedDomain = establishedDomain
        self.requestDomain = requestDomain
        self.responseDomain = responseDomain
        self.authorizationScheme = authorizationScheme
        self.sequenceHeaderWireName = sequenceHeaderWireName
        self.requestMACHeaderWireName = requestMACHeaderWireName
        self.responseMACHeaderWireName = responseMACHeaderWireName
        self.keychainService = keychainService
        self.keychainAccount = keychainAccount
        self.authKeyIdentifier = authKeyIdentifier
        self.providerIdentifier = providerIdentifier
        self.serviceIdentifier = serviceIdentifier
        self.endpoint = endpoint
        self.requestPath = requestPath
        self.challengePath = challengePath
        self.establishPath = establishPath
        self.restrictRecallToExportableMethod = restrictRecallToExportableMethod
        self.hostedEstatesMethod = hostedEstatesMethod
        self.openManagerSetupWindowMethod = openManagerSetupWindowMethod
        self.productName = productName
        self.daemonStartCommand = daemonStartCommand
    }
}
