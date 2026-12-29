extension MootAIProtocol {
    /// One request frame: a decoded request, or a classifierLoad refused at decode for a non-ASCII task kind or language.
    public enum RequestFrame: Equatable, Sendable {
        case request(Request)
        case refusedClassifierLoad(RefusedClassifierLoad)
    }
}
