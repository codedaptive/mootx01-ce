extension LoRABaseCharge {
    static func installedBytes(_ package: InstalledModelPackage) -> Int64 {
        package.files.reduce(0) { total, file in
            let (sum, overflow) = total.addingReportingOverflow(file.bytes)
            return overflow ? Int64.max : sum
        }
    }
}
