import GeniusLocusKit

extension GLKMigrationCatalog {
    /// The source formats of the hops this build compiles, one per enabled
    /// `GLK_MIGRATION_V1_N_TO_V1_M` trait flag.
    public static var compiledHops: Set<EstateFormatVersion> {
        var hops: Set<EstateFormatVersion> = []
        #if GLK_MIGRATION_V1_0_TO_V1_1
        hops.insert(.v1_0)
        #endif
        #if GLK_MIGRATION_V1_4_TO_V1_5
        hops.insert(.v1_4)
        #endif
        #if GLK_MIGRATION_V1_5_TO_V1_6
        hops.insert(.v1_5)
        #endif
        #if GLK_MIGRATION_V1_6_TO_V1_7
        hops.insert(.v1_6)
        #endif
        #if GLK_MIGRATION_V1_7_TO_V1_8
        hops.insert(.v1_7)
        #endif
        #if GLK_MIGRATION_V1_8_TO_V1_9
        hops.insert(.v1_8)
        #endif
        #if GLK_MIGRATION_V1_9_TO_V1_10
        hops.insert(.v1_9)
        #endif
        #if GLK_MIGRATION_V1_10_TO_V1_11
        hops.insert(.v1_10)
        #endif
        #if GLK_MIGRATION_V1_11_TO_V1_12
        hops.insert(.v1_11)
        #endif
        #if GLK_MIGRATION_V1_12_TO_V1_13
        hops.insert(.v1_12)
        #endif
        #if GLK_MIGRATION_V1_13_TO_V1_14
        hops.insert(.v1_13)
        #endif
        #if GLK_MIGRATION_V1_14_TO_V1_15
        hops.insert(.v1_14)
        #endif
        #if GLK_MIGRATION_V1_15_TO_V1_16
        hops.insert(.v1_15)
        #endif
        #if GLK_MIGRATION_V1_16_TO_V1_17
        hops.insert(.v1_16)
        #endif
        #if GLK_MIGRATION_V1_17_TO_V1_18
        hops.insert(.v1_17)
        #endif
        #if GLK_MIGRATION_V1_18_TO_V1_19
        hops.insert(.v1_18)
        #endif
        return hops
    }
}
