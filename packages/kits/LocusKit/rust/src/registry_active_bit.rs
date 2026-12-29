//! Bit 0 of a model registry's `is_active` bitmap marks the active row
//! (`encoder_models`, `fact_extractor_models`); the twin of Swift's
//! `RegistryActiveBit`. The other bits are reserved, so every write here
//! changes the given flag alone: a projected read of the carriers, then one
//! UPDATE per row with the literal new value, because persistence-kit's
//! RowStore has no bitwise UPDATE expression.

mod registry_active_bit_impl;
mod registry_active_bit_struct;

pub(crate) use self::registry_active_bit_struct::RegistryActiveBit;
