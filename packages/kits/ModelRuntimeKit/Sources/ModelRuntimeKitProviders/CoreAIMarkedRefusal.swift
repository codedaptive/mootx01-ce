public protocol CoreAIMarkedRefusal: Error {
    var markers: [String] { get }
}
