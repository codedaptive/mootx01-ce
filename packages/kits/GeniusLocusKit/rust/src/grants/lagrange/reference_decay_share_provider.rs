// reference_decay_share_provider.rs — ReferenceDecayShareProvider, the deterministic
// seeded share provider, and its drift-based valid-share count.

use substrate_kernel::sha256;
use zeroize::Zeroizing;

use super::super::grant::DriftRate;
use super::{DecayFieldElement, DecaySharePoint, DecayShareProvider};

/// Deterministic, seeded reference share provider. A given (seed, threshold,
/// total_shares) always yields the same secret and shares, so the scope key is
/// reproducible.
pub struct ReferenceDecayShareProvider {
    pub total_shares: usize,
    pub threshold: usize,
    drift_rate: DriftRate,
    created_at: f64,   // Unix epoch seconds
    /// The planted secret (constant term c₀ of the sharing polynomial).
    /// Accessible for conformance tests that verify key_from_secret(secret).
    pub secret: DecayFieldElement,
    points: Vec<DecaySharePoint>,
}

impl ReferenceDecayShareProvider {
    /// Build shares for `(threshold, total_shares, drift_rate)` from `seed`.
    ///
    /// Coefficient derivation: `SHA256(seed + "decay-coef-{i}")`.
    /// Share evaluation uses Horner's method.
    pub fn new(
        threshold: usize,
        total_shares: usize,
        drift_rate: DriftRate,
        created_at: f64,
        seed: &[u8],
    ) -> Self {
        // Derive K coefficients by SHA-256. c₀ is the secret.
        let count = threshold.max(1);
        let mut coefficients: Vec<DecayFieldElement> = Vec::with_capacity(count);
        for index in 0..count {
            let suffix = format!("decay-coef-{index}");
            // Wipe each seed copy without reallocating while appending its suffix.
            let mut material = Zeroizing::new(Vec::with_capacity(seed.len() + suffix.len()));
            material.extend_from_slice(seed);
            material.extend_from_slice(suffix.as_bytes());
            let digest = sha256::hash(&material);
            coefficients.push(DecayFieldElement::from_big_endian(&digest));
        }
        let secret = coefficients[0];

        // Evaluate the polynomial at xᵢ = i (i = 1…N) by Horner's method.
        let mut points: Vec<DecaySharePoint> = Vec::with_capacity(total_shares);
        for share_index in 1..=total_shares {
            let x = DecayFieldElement::from_u64(share_index as u64);
            let mut y = coefficients[coefficients.len() - 1];
            for coef_index in (0..coefficients.len() - 1).rev() {
                y = y.mul(&x).add(&coefficients[coef_index]);
            }
            points.push(DecaySharePoint { x, y });
        }

        ReferenceDecayShareProvider {
            total_shares,
            threshold,
            drift_rate,
            created_at,
            secret,
            points,
        }
    }

    fn shares_lost_per_day(&self) -> f64 {
        match self.drift_rate {
            DriftRate::Slow => 1.0,
            DriftRate::Moderate => 5.0,
            DriftRate::Fast => 25.0,
        }
    }
}

impl DecayShareProvider for ReferenceDecayShareProvider {
    fn share_points(&self) -> &[DecaySharePoint] { &self.points }

    fn valid_share_count(&self, now: f64) -> usize {
        let elapsed = now - self.created_at;
        if elapsed <= 0.0 { return self.total_shares; }
        let lost = ((elapsed / 86_400.0) * self.shares_lost_per_day()) as usize;
        self.total_shares.saturating_sub(lost)
    }
}
