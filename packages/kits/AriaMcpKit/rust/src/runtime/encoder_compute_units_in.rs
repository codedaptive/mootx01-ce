/// The `encoder` settings in the settings directory `directory`, with the
/// refusal rule of `encoder_compute_units_for`, which chooses the directory.
pub(super) fn encoder_compute_units_in(directory: &std::path::Path) -> genius_locus_kit::EncoderComputeUnits {
    genius_locus_kit::EncoderComputeUnits::read(directory).unwrap_or_else(|reason| {
        eprintln!("mootx01 encoder: {reason}; both lanes stay on neural-engine");
        genius_locus_kit::EncoderComputeUnits::default()
    })
}
