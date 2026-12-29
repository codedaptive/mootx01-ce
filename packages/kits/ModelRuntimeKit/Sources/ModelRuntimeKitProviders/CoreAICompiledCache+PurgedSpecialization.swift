#if canImport(Darwin)
import Foundation

extension CoreAICompiledCache {
    public static func isPurgedSpecialization(_ error: any Error) -> Bool {
        let ns = error as NSError
        return ns.domain == "Foundation._GenericObjCError" && ns.code == 0
    }
}
#endif
