//! The stand-in a `jsconfig.json` is served as: none for one skipped at the base, so the search for
//! the config that governs a file goes on upward (spec SKIP-2, SKIP-3 (c), PROOF-4).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use oxc_resolver::TsConfig;
use serde_json::{Value, json};

use super::{Config, Loaded, absolute, clean};

/// The root the configs are served under: absolute on every system, and never made, since the
/// configs are served from memory.
fn root() -> PathBuf {
    clean(&std::env::temp_dir().join("yak-analyzer-tsconfig-stand-in"))
}

/// The config that governs `app/x.ts` at the base, with each config given read and named, by its
/// path from the root.
fn governing(configs: &[(&str, Value)]) -> Arc<TsConfig> {
    let loaded = Loaded {
        root: root(),
        configs: configs
            .iter()
            .map(|(path, fields)| {
                let fields = fields.as_object().expect("the fields are an object").clone();

                (
                    (*path).to_owned(),
                    Config {
                        fields,
                        extends: Vec::new(),
                        references: Vec::new(),
                    },
                )
            })
            .collect::<BTreeMap<_, _>>(),
        named: configs.iter().map(|(path, _)| (*path).to_owned()).collect(),
        skipping: true,
    };
    let configs = loaded.checked(&mut Vec::new()).expect("the base stops on no config");

    configs
        .governing("app/x.ts")
        .expect("the governing config can be read")
        .expect("a config governs app/x.ts")
}

#[test]
fn a_skipped_jsconfig_gets_no_stand_in_and_the_search_goes_upward() {
    let config = governing(&[
        ("tsconfig.json", json!({})),
        ("app/jsconfig.json", json!({ "include": "src" })),
    ]);

    assert_eq!(config.path(), absolute(&root(), "tsconfig.json"));
}

#[test]
fn a_jsconfig_beside_a_skipped_tsconfig_governs_through_its_stand_in() {
    let config = governing(&[
        ("app/tsconfig.json", json!({ "include": "src" })),
        (
            "app/jsconfig.json",
            json!({ "compilerOptions": { "paths": { "~/*": ["./*"] } } }),
        ),
    ]);

    assert_eq!(config.path(), absolute(&root(), "app/tsconfig.json"));
    assert!(
        config
            .compiler_options
            .paths
            .as_ref()
            .is_some_and(|paths| paths.contains_key("~/*")),
        "the stand-in holds the jsconfig.json's `paths`"
    );
}
