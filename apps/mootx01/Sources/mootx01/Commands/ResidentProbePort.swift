import AriaResident
import MootInstallerCore

func residentProbePort(environment: [String: String]) -> Int {
    switch AriaResident.parseHTTPPort(banner: "mootx01", raw: environment["MOOTX01_HTTP_PORT"]) {
    case .unset, .refused, .port(0): MootPaths.defaultResidentPort
    case .port(let port): Int(port)
    }
}
