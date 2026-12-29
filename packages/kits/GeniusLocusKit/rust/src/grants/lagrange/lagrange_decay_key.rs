// lagrange_decay_key.rs — LagrangeDecayKey: Lagrange interpolation over GF(p)
// and scope-key derivation for custody mode 3.

use substrate_kernel::sha256;

use super::super::grant::GrantError;
use super::{DecayFieldElement, DecaySharePoint, DecayShareProvider};

/// Lagrange interpolation and scope-key derivation for custody mode 3.
pub struct LagrangeDecayKey;

impl LagrangeDecayKey {
    /// Lagrange interpolation at x=0 over GF(p): the constant term
    /// of the unique degree-(n−1) polynomial through `points`.
    ///
    /// L(0) = Σᵢ yᵢ · Πⱼ≠ᵢ (−xⱼ) / (xᵢ − xⱼ)
    ///
    /// Each basis denominator is inverted in GF(p) via Fermat, so the
    /// result is exact with no rounding.
    pub fn interpolate_constant_term(points: &[DecaySharePoint]) -> DecayFieldElement {
        let mut accumulator = DecayFieldElement::ZERO;
        for i in 0..points.len() {
            let mut numerator = DecayFieldElement::ONE;
            let mut denominator = DecayFieldElement::ONE;
            for j in 0..points.len() {
                if j == i { continue; }
                numerator = numerator.mul(&points[j].x.neg());
                denominator = denominator.mul(&points[i].x.sub(&points[j].x));
            }
            let basis = numerator.mul(&denominator.inv());
            accumulator = accumulator.add(&points[i].y.mul(&basis));
        }
        accumulator
    }

    /// Hash the reconstructed secret (SHA-256) to a 32-byte scope key.
    ///
    /// Uses the in-repo `sha256::hash`, so the key is identical on every platform.
    pub fn key_from_secret(secret: &DecayFieldElement) -> [u8; 32] {
        sha256::hash(&secret.to_big_endian())
    }

    /// Reconstruct the scope key from a share provider at `now`.
    ///
    /// If fewer than `threshold` shares remain valid the key has decayed
    /// past recovery (Appendix B.7): returns `Err(GrantError::KeyDecayed)`.
    /// Otherwise interpolates the secret and hashes it to the scope key.
    pub fn reconstruct(
        threshold: usize,
        provider: &dyn DecayShareProvider,
        now: f64,
    ) -> Result<[u8; 32], GrantError> {
        let valid = provider.valid_share_count(now);
        if valid < threshold { return Err(GrantError::KeyDecayed); }
        // Drift consumes from the tail; the first `threshold` points are valid.
        let chosen: Vec<DecaySharePoint> = provider.share_points()[..threshold].to_vec();
        let secret = Self::interpolate_constant_term(&chosen);
        Ok(Self::key_from_secret(&secret))
    }
}
