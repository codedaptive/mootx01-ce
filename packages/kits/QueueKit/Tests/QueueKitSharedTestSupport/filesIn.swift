import Foundation

public func filesIn(_ root: URL, _ sub: String) -> [String] {
    ((try? FileManager.default.contentsOfDirectory(
        atPath: root.appendingPathComponent(sub).path)) ?? []).sorted()
}
