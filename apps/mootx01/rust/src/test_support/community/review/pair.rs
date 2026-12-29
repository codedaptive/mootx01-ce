//! `pair`: two drawers with one subject, `OLD` filed a second before `NEW`.

use locus_kit::{adjectives::AdjectiveSensitivity as Sensitivity, drawer::Drawer};

use super::drawer::drawer;
use super::review_fake_constants::{NEW, NOW, OLD};

pub fn pair(public: bool, sensitivity: Sensitivity) -> Vec<Drawer> {
    vec![drawer(OLD, NOW - 3600000, "Research notes", "Older notes", sensitivity, public),
         drawer(NEW, NOW - 3599000, "Research notes", "Newer notes", sensitivity, public)]
}
