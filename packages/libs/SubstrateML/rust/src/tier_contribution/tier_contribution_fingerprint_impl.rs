// tier_contribution/tier_contribution_fingerprint_impl.rs
//
// Inherent impl of `TierContributionFingerprint`.

use substrate_kernel::kernel::PortableKernel;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

use super::{FederationCase, TierContribution, TierContributionFingerprint};

impl TierContributionFingerprint {
    /// Build a contribution by OR-reducing a slice of shareable
    /// fingerprints (caller must have computed them under the
    /// pairing's shared hyperplane family).
    ///
    /// Routes the OR-reduction through `PortableKernel::for_current_platform`,
    /// which returns `SimdKernel` only on aarch64 with the `simd-nightly`
    /// feature and `ScalarKernel` otherwise. The cookbook §12.3 mathematical
    /// definition is preserved (commutative, associative, idempotent OR over
    /// the input cohort); the kernel layer just chooses how to execute it.
    pub fn build(estate_uuid: [u8; 16],
                 federation_case: FederationCase,
                 shareable: &[Fingerprint256],
                 hlc: HLC) -> TierContribution {
        let kernel = PortableKernel::for_current_platform();
        let aggregate = kernel.or_reduce_256(shareable);
        TierContribution {
            estate_uuid,
            federation_case,
            row_count: shareable.len() as u32,
            aggregate,
            hlc,
        }
    }

    /// Serialize to the 64-byte canonical wire format.
    pub fn encode(contrib: &TierContribution) -> [u8; 64] {
        let mut out = [0_u8; 64];
        out[0..16].copy_from_slice(&contrib.estate_uuid);
        out[16..20].copy_from_slice(&contrib.federation_case.raw().to_be_bytes());
        out[20..24].copy_from_slice(&contrib.row_count.to_be_bytes());
        out[24..32].copy_from_slice(&contrib.aggregate.block0.to_be_bytes());
        out[32..40].copy_from_slice(&contrib.aggregate.block1.to_be_bytes());
        out[40..48].copy_from_slice(&contrib.aggregate.block2.to_be_bytes());
        out[48..56].copy_from_slice(&contrib.aggregate.block3.to_be_bytes());
        out[56..64].copy_from_slice(&contrib.hlc.packed().to_be_bytes());
        out
    }

    /// Deserialize from the 64-byte canonical wire format.
    pub fn decode(bytes: &[u8]) -> Option<TierContribution> {
        if bytes.len() != 64 { return None; }
        let mut estate_uuid = [0_u8; 16];
        estate_uuid.copy_from_slice(&bytes[0..16]);

        let case_raw = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let federation_case = FederationCase::from_raw(case_raw)?;
        let row_count = u32::from_be_bytes(bytes[20..24].try_into().ok()?);

        let aggregate = Fingerprint256 {
            block0: u64::from_be_bytes(bytes[24..32].try_into().ok()?),
            block1: u64::from_be_bytes(bytes[32..40].try_into().ok()?),
            block2: u64::from_be_bytes(bytes[40..48].try_into().ok()?),
            block3: u64::from_be_bytes(bytes[48..56].try_into().ok()?),
        };
        let hlc_packed = u64::from_be_bytes(bytes[56..64].try_into().ok()?);
        let hlc = HLC::from_packed(hlc_packed);

        Some(TierContribution {
            estate_uuid, federation_case, row_count, aggregate, hlc,
        })
    }
}
