// pairing.rs
//
// Pairing handshake per cookbook § 12.2.
//
// Five-step protocol: nonce exchange, deterministic shared-family
// generation, family commit, initial audit-log sync, audit event.

mod combined_family_hash;
mod pairing_audit_payload;
mod pairing_handshake;
mod pairing_handshake_audit_impl;
mod pairing_handshake_impl;
mod pairing_nonce;
mod pairing_nonce_impl;
mod pairing_record;
mod pairing_record_impl;

pub use pairing_audit_payload::PairingAuditPayload;
pub use pairing_handshake::PairingHandshake;
pub use pairing_nonce::PairingNonce;
pub use pairing_record::PairingRecord;

#[cfg(test)]
use substrate_types::hlc::HLC;
#[cfg(test)]
use substrate_types::hyperplane::HyperplaneFamily;
#[cfg(test)]
use crate::tier_contribution::FederationCase;

#[cfg(test)]
mod shared_family_tests {
    use super::*;

    fn nonce() -> PairingNonce {
        let mut b = [0u8; 32];
        for (i, byte) in b.iter_mut().enumerate() { *byte = i as u8; }
        PairingNonce::new(b)
    }
    fn estate_a() -> [u8; 16] { [0x11u8; 16] }
    fn estate_b() -> [u8; 16] { [0x22u8; 16] }

    #[test]
    fn shared_family_is_block_families_of_expanded_seed() {
        let base = HyperplaneFamily::expand_seed_64(nonce().seed_with(estate_a(), estate_b()));
        // Compare sparse and full density to check density is forwarded.
        for density in [0.5, 1.0] {
            let shared = PairingHandshake::generate_shared_family(&nonce(), estate_a(), estate_b(), density);
            assert_eq!(shared, HyperplaneFamily::block_families(&base, density));
        }
        let sparse = PairingHandshake::generate_shared_family(&nonce(), estate_a(), estate_b(), 0.5);
        let dense = PairingHandshake::generate_shared_family(&nonce(), estate_a(), estate_b(), 1.0);
        assert_ne!(sparse, dense);
    }

    #[test]
    fn shared_family_is_order_independent() {
        let ab = PairingHandshake::generate_shared_family(&nonce(), estate_a(), estate_b(), 1.0);
        let ba = PairingHandshake::generate_shared_family(&nonce(), estate_b(), estate_a(), 1.0);
        let h_ab: Vec<u64> = ab.iter().map(|f| f.canonical_hash()).collect();
        let h_ba: Vec<u64> = ba.iter().map(|f| f.canonical_hash()).collect();
        assert_eq!(h_ab, h_ba);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use substrate_types::hyperplane::Hyperplane;

    fn zero_families() -> [HyperplaneFamily; 4] {
        std::array::from_fn(|index| {
            HyperplaneFamily::new(index, 64, vec![Hyperplane::new(vec![0], vec![0], 64); 64])
        })
    }

    #[test]
    fn shared_family_key_format() {
        let peer = [0x22; 16];
        assert_eq!(PairingHandshake::shared_family_key(FederationCase::Household, &peer), "H_shared_household_22222222");
        assert_eq!(PairingHandshake::shared_family_key(FederationCase::Fleet, &peer), "H_shared_fleet_22222222");
        assert_eq!(PairingHandshake::shared_family_key(FederationCase::Industry, &peer), "H_shared_industry_22222222");
    }

    #[test]
    fn shared_family_key_is_lowercase_hex() {
        let peer = [0xab, 0xcd, 0xef, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(PairingHandshake::shared_family_key(FederationCase::Household, &peer), "H_shared_household_abcdef01");
    }

    #[test]
    fn build_pair_event_fields() {
        let peer = [0x22; 16];
        let hlc = HLC { physical_time: 123, logical_count: 4, node_id: 5 };
        let event = PairingHandshake::build_pair_event(peer, FederationCase::Fleet, &zero_families(), hlc);
        assert_eq!(event.mutation_kind, "pair");
        assert_eq!(event.peer_estate, peer);
        assert_eq!(event.federation_case, FederationCase::Fleet);
        assert_eq!(event.shared_family_hash, 0x2cf25c7099e0aaec);
        assert_eq!(event.hlc, hlc);
    }

    #[test]
    fn build_unpair_event_fields() {
        let peer = [0x22; 16];
        let hlc = HLC { physical_time: 123, logical_count: 4, node_id: 5 };
        let event = PairingHandshake::build_unpair_event(peer, FederationCase::Fleet, &zero_families(), hlc);
        assert_eq!(event.mutation_kind, "unpair");
        assert_eq!(event.peer_estate, peer);
        assert_eq!(event.federation_case, FederationCase::Fleet);
        assert_eq!(event.shared_family_hash, 0x2cf25c7099e0aaec);
        assert_eq!(event.hlc, hlc);
    }

    #[test]
    fn seed_with_pinned_value() {
        let nonce = PairingNonce::new(std::array::from_fn(|i| i as u8));
        assert_eq!(nonce.seed_with([0x11; 16], [0x22; 16]), 0xec433359ba2626b5);
        assert_eq!(nonce.seed_with([0x22; 16], [0x11; 16]), 0xec433359ba2626b5);
    }

    #[test]
    fn record_is_active() {
        let hlc = HLC { physical_time: 123, logical_count: 4, node_id: 5 };
        let mut record = PairingRecord {
            peer_estate: [0x22; 16], federation_case: FederationCase::Fleet,
            shared_family_key: "H_shared_fleet_22222222".to_string(),
            paired_at: hlc, dissolved_at: None, last_sync_at: hlc,
        };
        assert!(record.is_active());
        record.dissolved_at = Some(hlc);
        assert!(!record.is_active());
    }
}

