//! ThemeWeather: the "what's rising, what's fading" recipe (Lens 2, Topics).
//! For each room, compare historical presence (raw count) with recent attention
//! (decay-weighted mass by capture time) using NeuronKit `theme_weather`. The
//! result is momentum, not just presence.
//!
//! Sequencing only: recall via GLK, then NeuronKit `recency_weight` and
//! `theme_weather` (SubstrateML decay). Read-only.

mod run_theme_weather;

pub use run_theme_weather::run_theme_weather;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
