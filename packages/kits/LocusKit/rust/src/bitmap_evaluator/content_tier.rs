use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Content-tier evaluation (§ 7.9.4 step 4)
    // -----------------------------------------------------------------

    pub(super) fn evaluate_content_tier(chain: &[Filter], drawer: &Drawer) -> Result<bool, LocusKitError> {
        for filter in chain {
            if !Self::evaluate_content(filter, drawer)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Classifier — does `f` (or any of its children) name a
    /// content-tier concern? Same role as `is_structural_filter` at
    /// the content tier; keeps a `Not(<bitmap filter>)` from flipping
    /// to `false` here.
    pub(super) fn is_content_filter(f: &Filter) -> bool {
        match f {
            Filter::ContentMatches(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::is_content_filter),
            Filter::Not(inner) => Self::is_content_filter(inner),
            _ => false,
        }
    }

    pub(super) fn evaluate_content(filter: &Filter, drawer: &Drawer) -> Result<bool, LocusKitError> {
        match filter {
            Filter::ContentMatches(s) => {
                // Case-insensitive ContentMatches folds with Unicode lowercase, not locale collation.
                let haystack = drawer.content.to_lowercase();
                let needle = s.to_lowercase();
                Ok(haystack.contains(&needle))
            }
            Filter::All(fs) => {
                for f in fs.iter().filter(|f| Self::is_content_filter(f)) {
                    if !Self::evaluate_content(f, drawer)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            Filter::Any(fs) => {
                let content_children: Vec<&Filter> =
                    fs.iter().filter(|f| Self::is_content_filter(f)).collect();
                if content_children.is_empty() {
                    return Ok(true);
                }
                for f in content_children {
                    if Self::evaluate_content(f, drawer)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            Filter::Not(f) => {
                if Self::is_content_filter(f) {
                    Ok(!Self::evaluate_content(f, drawer)?)
                } else {
                    Ok(true)
                }
            }
            // Bitmap and structured cases pass at this tier.
            _ => Ok(true),
        }
    }
}
