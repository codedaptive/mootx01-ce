import Foundation

public enum JudgeLabDirectory {
    public static func url(package name: String) -> URL? {
        ProcessInfo.processInfo.environment["MOOT_JUDGE_LAB_DIR"].flatMap {
            $0.isEmpty ? nil : URL(fileURLWithPath: $0).appendingPathComponent(name)
        }
    }
}
