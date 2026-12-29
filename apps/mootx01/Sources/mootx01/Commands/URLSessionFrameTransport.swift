#if os(macOS)
import Foundation
import ServingLib

struct URLSessionFrameTransport: ServingFrameTransport {
    let session: URLSession

    func post(_ frame: Data, to endpoint: URL) async throws -> ServingHTTPReply {
        var request = URLRequest(url: endpoint)
        request.httpMethod = "POST"
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.httpBody = frame
        let (data, response) = try await session.data(for: request)
        return ServingHTTPReply(status: (response as? HTTPURLResponse)?.statusCode, body: data)
    }
}

#endif
