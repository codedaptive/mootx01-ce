//! The shrink of every peak's first-wave window.
use super::support::{checked, Scores};
use super::{FactFinderDropRule, FactFinderLoopAsk, FactFinderLoopParameters, FactFinderLoopPeak, FactFinderLoopShrink, FactFinderLoopWindow, FactFinderShrinkSides, EPS};
use fact_extraction_kit::FactExtractionError;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
}

/// One peak's shrink in progress.
struct Trim {
    kind: String,
    window: usize,
    span: FactFinderLoopWindow,
    peak: f64,
    current: f64,
    sides: &'static [Side],
    side: usize,
    asks: Vec<FactFinderLoopAsk>,
}

impl Trim {
    /// The next range to score, moving to the next side while fewer than one word would remain; `None` when done.
    fn proposal(&mut self, trim: usize) -> Option<FactFinderLoopWindow> {
        while let Some(side) = self.sides.get(self.side) {
            if self.span.hi > self.span.lo + trim {
                let FactFinderLoopWindow { lo, hi } = self.span;
                return Some(match side {
                    Side::Left => FactFinderLoopWindow { lo: lo + trim, hi },
                    Side::Right => FactFinderLoopWindow { lo, hi: hi - trim },
                });
            }
            self.side += 1;
        }
        None
    }

    /// Keeps `asked` unless its score drops by at least `drop` from the rule's baseline, which ends the side.
    fn answer(&mut self, asked: FactFinderLoopWindow, scores: &Scores, parameters: &FactFinderLoopParameters) {
        let score = scores.get(&self.kind).copied().unwrap_or(0.0);
        self.asks.push(FactFinderLoopAsk { lo: asked.lo, hi: asked.hi, score });
        let baseline = match parameters.drop_rule {
            FactFinderDropRule::Step => self.current,
            FactFinderDropRule::Peak => self.peak,
        };
        if baseline - score >= parameters.drop - EPS {
            self.side += 1;
        } else {
            self.span = asked;
            self.current = score;
        }
    }
}

/// Shrinks every peak's first-wave window together: each round asks `score`
/// once for every live peak's next range, in peak order. Results are in peak order.
pub fn shrink<S>(
    peaks: &[FactFinderLoopPeak],
    windows: &[FactFinderLoopWindow],
    parameters: &FactFinderLoopParameters,
    mut score: S,
) -> Result<Vec<FactFinderLoopShrink>, FactExtractionError>
where
    S: FnMut(&[FactFinderLoopWindow]) -> Result<Vec<BTreeMap<String, f64>>, FactExtractionError>,
{
    let sides: &'static [Side] = match parameters.shrink_sides {
        FactFinderShrinkSides::Left => &[Side::Left],
        FactFinderShrinkSides::Right => &[Side::Right],
        FactFinderShrinkSides::Both => &[Side::Left, Side::Right],
    };
    let mut trims: Vec<Trim> = peaks
        .iter()
        .map(|peak| Trim {
            kind: peak.kind.clone(),
            window: peak.window,
            span: windows[peak.window],
            peak: peak.score,
            current: peak.score,
            sides,
            side: 0,
            asks: Vec::new(),
        })
        .collect();
    loop {
        let live: Vec<(usize, FactFinderLoopWindow)> = trims
            .iter_mut()
            .enumerate()
            .filter_map(|(index, trim)| trim.proposal(parameters.trim_words).map(|asked| (index, asked)))
            .collect();
        if live.is_empty() {
            break;
        }
        let asked: Vec<FactFinderLoopWindow> = live.iter().map(|(_, window)| *window).collect();
        let answers = checked(score(&asked)?, asked.len())?;
        for ((index, window), scores) in live.into_iter().zip(&answers) {
            trims[index].answer(window, scores, parameters);
        }
    }
    Ok(trims
        .into_iter()
        .map(|trim| FactFinderLoopShrink {
            result: FactFinderLoopAsk { lo: trim.span.lo, hi: trim.span.hi, score: trim.current },
            kind: trim.kind,
            window: trim.window,
            asks: trim.asks,
        })
        .collect())
}
