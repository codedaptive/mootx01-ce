import Foundation

extension MootAIProtocol {
    public static func readRequest(from handle: FileHandle, allowCleanEOF: Bool = false) throws -> RequestFrame? {
        guard let payload = try readFrame(from: handle, allowCleanEOF: allowCleanEOF) else { return nil }
        do {
            return .request(try JSONDecoder().decode(Request.self, from: payload))
        } catch RuntimeFailure.unsupportedPackage {
            do {
                return .refusedClassifierLoad(try RefusedClassifierLoad(payload: payload))
            } catch {
                throw ProtocolError.decode(String(describing: error))
            }
        } catch {
            throw ProtocolError.decode(String(describing: error))
        }
    }
}
