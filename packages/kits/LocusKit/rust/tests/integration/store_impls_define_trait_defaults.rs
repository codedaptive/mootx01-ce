// Every product `impl DrawerStore` in src (not test fakes) defines each defaulted
// trait method itself, except the five in EXEMPT. This test reads source on
// purpose (Bob, 2026-11-19: the retired review rule comes back as a test):
// calling an impl cannot reveal a missed method, because Rust silently uses the
// trait default instead.
// EXEMPT is the defaults the store core and some product impls leave to the trait
// (some wrappers forward `taxonomy` or `all_active_tunnels` to an inner store that
// keeps the default). Each reaches its data only through trait methods the impls forward,
// so keeping it changes nothing: `metadata` and
// `has_association_between_drawers` run their
// own query through `storage()` (and keep their own refusal when it is None),
// `all_active_tunnels` filters `all_tunnels`, `taxonomy` returns `list_wings`,
// and `atomic_file_conflict_proposal` calls `atomic_file_conflict_proposals`.
// The other defaults built on trait methods (`get_drawers`, the
// `all_drawers_bounded*` family, `publish_extracted_facts_with_derivation`) are
// overridden by every product impl, so they stay required.
// What counts as product: items and fns gated to tests (`cfg(test)`, or `any` / `all`
// with `test` among the arguments) are skipped, inline modules are entered, and an
// out-of-line module is skipped when the file declaring it gates its `mod X;` to
// tests at the file's top level (a gated `mod X;` inside an inline module is not
// read; src has none). Prefixed literals (`b".."`, `br#".."#`, `c".."`) are opaque like plain ones.
// Further checks: each exempt body's only `self.` call is the method named above and
// it contains no `Err` (`exempt_defaults_only_forward_to_required_methods`);
// `DrawerStoreCore` defines none of the five, so the defaults stay in use
// (`core_keeps_every_exempt_default`); and the scanner finds known methods and the
// exact method counts of the real trait (`trait_anchors_hold_on_the_tree_and_fail_on_a_truncated_trait`,
// which calls `trait_anchors_hold` from the support file).
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::store_impls_define_trait_defaults_support::*;

#[test]
fn product_stores_override_every_non_combiner_default() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let trait_source = fs::read_to_string(src.join("drawer_store.rs")).unwrap();
    let defaults = default_methods(&trait_source);
    assert!(defaults.len() >= 150, "only {} default methods parsed", defaults.len());
    if let Err(error) = trait_anchors_hold(&trait_source) { panic!("{error}"); }
    for name in EXEMPT { assert!(defaults.contains(name), "exempt method {name} is not a trait default"); }
    let mut files = Vec::new();
    rust_files(&src, true, &mut files);
    files.sort();
    let required: BTreeSet<_> = defaults.iter().filter(|name| !EXEMPT.contains(&name.as_str())).cloned().collect();
    let mut found = BTreeSet::new();
    let mut violations = Vec::new();
    for path in files {
        for (name, defined) in product_impls(&fs::read_to_string(&path).unwrap()) {
            let missing: Vec<_> = required.difference(&defined).cloned().collect();
            if !missing.is_empty() {
                violations.push(format!("{}: {name}: {}", path.strip_prefix(&src).unwrap().display(), missing.join(", ")));
            }
            found.insert(name);
        }
    }
    for name in ["DrawerStoreCore", "InMemoryDrawerStore", "SqliteDrawerStore", "PostgresDrawerStore", "std::sync::Arc<dyn DrawerStore>"] {
        assert!(found.contains(name), "product impl not found: {name}; found {found:?}");
    }
    assert!(violations.is_empty(), "missing DrawerStore defaults:\n{}", violations.join("\n"));
}

#[test]
fn exempt_defaults_only_forward_to_required_methods() {
    let source = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/drawer_store.rs")).unwrap();
    let bodies = default_bodies(&source);
    let ts = tokens(&source);
    let trait_at = ts.windows(2).position(|w| w[0] == "trait" && w[1] == "DrawerStore").unwrap();
    let open = (trait_at + 2..ts.len()).find(|&i| ts[i] == "{").unwrap();
    let trait_methods: BTreeSet<_> = methods(&ts, open).into_iter().map(|(name, _)| name).collect();
    let expected = [
        ("metadata", "storage"),
        ("has_association_between_drawers", "storage"),
        ("all_active_tunnels", "all_tunnels"),
        ("taxonomy", "list_wings"),
        ("atomic_file_conflict_proposal", "atomic_file_conflict_proposals"),
    ];
    for name in EXEMPT {
        let body = bodies.get(name).unwrap_or_else(|| panic!("missing default body: {name}"));
        let callee = expected.iter().find(|(method, _)| *method == name).unwrap().1;
        assert_eq!(self_calls(body), BTreeSet::from([callee.to_owned()]), "{name}");
        assert!(!body.iter().any(|token| token == "Err"), "{name} contains Err");
        assert!(trait_methods.contains(callee), "{callee} is not a trait method");
        assert!(!EXEMPT.contains(&callee), "{callee} is exempt");
    }
}

#[test]
fn core_keeps_every_exempt_default() {
    let source = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/drawer_store_inmemory.rs")).unwrap();
    let impls = product_impls(&source);
    let (_, methods) = impls.iter().find(|(name, _)| name == "DrawerStoreCore").expect("DrawerStoreCore impl not found");
    assert!(EXEMPT.iter().all(|name| !methods.contains(*name)), "core overrides an exempt default");
}

#[test]
fn trait_anchors_hold_on_the_tree_and_fail_on_a_truncated_trait() {
    let source = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/drawer_store.rs")).unwrap();
    assert!(trait_anchors_hold(&source).is_ok());
    let defaults = (0..150).map(|i| format!("fn filler_{i}(&self) {{}} ")).collect::<String>();
    let base = format!("trait DrawerStore {{ {defaults} fn set_source_mutation_observer(&self) {{}} fn add_tunnel_audited(&self) {{}} fn unretire_tunnel_audited(&self) {{}} fn set_meta(&self); fn all_drawers(&self); fn room_level_fingerprints(&self);");
    let missing = format!("{base} fn read_manifest(&self); }}");
    let error = trait_anchors_hold(&missing).expect_err("missing fingerprint anchor must fail");
    assert!(error.contains("get_container_fingerprint"), "{error}");
    let bodied_required = format!("{base} fn get_container_fingerprint(&self) {{}} fn read_manifest(&self) {{}} }}");
    assert!(trait_anchors_hold(&bodied_required).is_err());
}
