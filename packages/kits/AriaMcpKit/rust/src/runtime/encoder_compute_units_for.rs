use super::{encoder_compute_units_in, settings_directory_for};

/// The estate's `encoder` settings (`compute_unit`, `bulk_compute_unit`;
/// GeniusLocusKit `EncoderComputeUnits`) from the settings directory `record`
/// uses: its own directory for a transient estate (an unregistered `--db`
/// path), the product configuration directory otherwise (as `run` reads the
/// fact-extraction settings). A
/// setting the read refuses keeps both lanes on the Neural Engine and is
/// printed on stderr, so the refusal is never silent. `EstateOpening::for_record`
/// carries the result to the open.
pub fn encoder_compute_units_for(record: &genius_locus_kit::EstateRecord) -> genius_locus_kit::EncoderComputeUnits {
    encoder_compute_units_in(&settings_directory_for(record))
}
