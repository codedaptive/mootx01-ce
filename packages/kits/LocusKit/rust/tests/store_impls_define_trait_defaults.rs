// codechi:test zut
// The fixed-text checks of the DrawerStore source scanner; the real-tree checks are
// in tests/integration/store_impls_define_trait_defaults.rs.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::store_impls_define_trait_defaults_support::*;

#[test]
fn scanner_distinguishes_defaults_comments_literals_and_lifetimes() {
    let source = r###"
        trait DrawerStore {
            fn required<'a>(&self, text: &'a str);
            fn provided(&self) { let _ = '{'; let _ = "}"; let _ = r#"{ }"#; /* { /* } */ } */ }
            // fn bogus() { }
        }
    "###;
    assert_eq!(default_methods(source), BTreeSet::from(["provided".to_owned()]));
}

#[test]
fn scanner_ignores_nested_impls_and_test_only_module_declarations() {
    let source = "impl DrawerStore for Real { fn present(&self) {} } #[cfg(test)] mod tests { impl DrawerStore for Fake { fn hidden(&self) {} } }";
    let impls = product_impls(source);
    assert_eq!(impls, vec![("Real".to_owned(), BTreeSet::from(["present".to_owned()]))]);
    assert_eq!(test_only_modules("#[cfg(test)] mod fake; mod product;"), BTreeSet::from(["fake".to_owned()]));
    let test_file = "#![allow(dead_code)] #![cfg(test)] impl DrawerStore for Fake { fn hidden(&self) {} }";
    assert!(product_impls(test_file).is_empty(), "a file gated by an inner cfg(test) must be excluded");
    let nested = "mod tests { #![cfg(test)] impl DrawerStore for Fake {} } impl DrawerStore for Real {}";
    assert_eq!(product_impls(nested), vec![("Real".to_owned(), BTreeSet::new())]);
    let gated_item = "#[cfg(test)] impl DrawerStore for Fake {} #[cfg(test)] use x; impl DrawerStore for Real {}";
    assert_eq!(product_impls(gated_item), vec![("Real".to_owned(), BTreeSet::new())], "an impl under an outer cfg(test) must be excluded, and only that item");
}

#[test]
fn scanner_enters_inline_product_modules() {
    let source = "mod inner { impl DrawerStore for Inner { fn a(&self) {} } }";
    assert_eq!(product_impls(source), vec![("Inner".to_owned(), BTreeSet::from(["a".to_owned()]))]);
}

#[test]
fn scanner_reads_impl_headers_with_semicolons() {
    let source = "impl DrawerStore for [u8; 4] { fn a(&self) {} } impl DrawerStore for Real {}";
    assert_eq!(product_impls(source), vec![
        ("[u8;4]".to_owned(), BTreeSet::from(["a".to_owned()])),
        ("Real".to_owned(), BTreeSet::new()),
    ]);
}

#[test]
fn scanner_skips_inline_test_modules() {
    let source = r#"#[cfg(test)] mod t { impl DrawerStore for Fake {} } #[cfg(any(test, feature = "test-seams"))] mod s { impl DrawerStore for Fake {} } impl DrawerStore for Real {}"#;
    assert_eq!(product_impls(source), vec![("Real".to_owned(), BTreeSet::new())]);
}

#[test]
fn test_only_fns_do_not_count_as_overrides() {
    let source = r#"impl DrawerStore for Real { #[cfg(test)] fn hidden(&self) {} #[cfg(any(test, feature = "x"))] fn seam(&self) {} fn shown(&self) {} }"#;
    assert_eq!(product_impls(source), vec![("Real".to_owned(), BTreeSet::from(["shown".to_owned()]))]);
}

#[test]
fn compound_test_cfgs_exclude_items() {
    let source = r#"#[cfg(any(test, feature = "test-seams"))] impl DrawerStore for A {} #[cfg(all(test, unix))] impl DrawerStore for B {} #[cfg(test)] #[allow(dead_code)] impl DrawerStore for C {} #[cfg(not(test))] impl DrawerStore for Real {}"#;
    assert_eq!(product_impls(source), vec![("Real".to_owned(), BTreeSet::new())]);
}

#[test]
fn test_only_module_declarations_cover_compound_gates() {
    let source = r#"#[cfg(any(test, feature = "test-seams"))] mod seam; #[cfg(test)] pub(crate) mod fake; #[cfg(test)] #[allow(dead_code)] mod fake2; #[cfg(not(test))] mod real; mod product;"#;
    assert_eq!(test_only_modules(source), BTreeSet::from(["seam".to_owned(), "fake".to_owned(), "fake2".to_owned()]));
    assert_eq!(module_dir(Path::new("src/lib.rs")), PathBuf::from("src"));
    assert_eq!(module_dir(Path::new("src/foo.rs")), PathBuf::from("src/foo"));
    assert_eq!(module_dir(Path::new("src/foo/mod.rs")), PathBuf::from("src/foo"));
}

#[test]
fn raw_byte_strings_are_opaque() {
    let source = r##"trait DrawerStore { fn real(&self) { let _ = br#"a " } fn bogus(&self) { "#; let _ = b"}"; let _ = c"{"; } }"##;
    assert_eq!(default_methods(source), BTreeSet::from(["real".to_owned()]));
}

#[test]
fn trait_anchors_pin_the_exact_method_counts() {
    // Every named anchor in place, but 154 defaults instead of the trait's 158: the
    // shape of a scan that silently loses four methods.
    let defaults = (0..150).map(|i| format!("fn filler_{i}(&self) {{}} ")).collect::<String>();
    let short = format!("trait DrawerStore {{ {defaults} fn set_source_mutation_observer(&self) {{}} fn add_tunnel_audited(&self) {{}} fn unretire_tunnel_audited(&self) {{}} fn get_container_fingerprint(&self) {{}} fn read_manifest(&self); fn set_meta(&self); fn all_drawers(&self); fn room_level_fingerprints(&self); }}");
    let error = trait_anchors_hold(&short).expect_err("a scan short of the trait's defaults must fail");
    assert!(error.contains("154 defaults"), "{error}");
}
