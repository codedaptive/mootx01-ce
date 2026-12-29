import AriaMCPWire
import ServingLib
import Foundation

/// Read and decode the authenticated first-party hosted-estates method.
public enum HostedEstatesReader {
    /// Decode the result envelope, failing the whole read for any malformed row.
    public static func decode(
        result: JSONValue
    ) -> Result<HostedEstatesListing, HostedEstatesReadFailure> {
        guard let hosted = result.objectValue?["hosted"]?.arrayValue else {
            return .failure(.missingHosted)
        }
        var estates: [HostedEstate] = []
        for (index, entry) in hosted.enumerated() {
            guard let row = entry.objectValue,
                  let estateUUID = row["estateUUID"]?.stringValue,
                  let estateName = row["estateName"]?.stringValue,
                  let kind = row["kind"]?.stringValue,
                  let backend = row["backend"]?.stringValue,
                  let mountState = row["mountState"]?.stringValue,
                  let dutyState = row["dutyState"]?.stringValue else {
                return .failure(.malformedEntry(index: index))
            }
            estates.append(HostedEstate(
                estateUUID: estateUUID,
                estateName: estateName,
                kind: kind,
                backend: backend,
                mountState: HostedEstateMountState(wireValue: mountState),
                dutyState: HostedEstateDutyState(wireValue: dutyState)
            ))
        }
        return .success(HostedEstatesListing(estates: estates))
    }

    /// Decode a JSON-RPC result or retain its error code as a read failure.
    public static func decode(
        _ response: JSONRPCResponse
    ) -> Result<HostedEstatesListing, HostedEstatesReadFailure> {
        switch response.payload {
        case .result(let result):
            return decode(result: result)
        case .error(let error):
            return .failure(.rpcError(code: error.code))
        }
    }

    /// Send a parameterless, id-bearing read through the authenticated caller.
    public static func read(
        from caller: any MootEstateCalling
    ) async -> Result<HostedEstatesListing, HostedEstatesReadFailure> {
        let request = JSONRPCRequest(
            id: .string(UUID().uuidString),
            method: ServingProfile.mootx01.hostedEstatesMethod,
            params: nil
        )
        guard let response = await caller.handle(request) else {
            return .failure(.unanswered)
        }
        return decode(response)
    }
}
