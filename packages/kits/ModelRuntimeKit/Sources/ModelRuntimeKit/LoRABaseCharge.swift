public enum LoRABaseCharge {
    public static func bytes(measuredPeakBytes: Int64?, installed: InstalledModelPackage?) -> Int64 {
        max(measuredPeakBytes ?? 0, installed.map(installedBytes) ?? 0)
    }
}
