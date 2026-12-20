//! `contract/schema.json` is made from the Rust types. React and Go check their own types against
//! it, so it must never fall behind, and every fixture must fit it.

use serde_json::{json, Value};
use std::path::PathBuf;

fn contract_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contract")
}

fn read_json(path: &PathBuf) -> Value {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{} is not JSON: {e}", path.display()))
}

#[test]
fn schema_file_is_current() {
    let schema = inertia_panel::schema::contract();
    let path = contract_dir().join("schema.json");
    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
        std::fs::write(&path, text).unwrap();
        return;
    }
    let saved = if path.exists() {
        read_json(&path)
    } else {
        json!({})
    };
    if saved != schema {
        let empty = serde_json::Map::new();
        let (now, old) = (
            schema["$defs"].as_object().unwrap(),
            saved["$defs"].as_object().unwrap_or(&empty),
        );
        let mut changed: Vec<&str> = now
            .keys()
            .chain(old.keys())
            .filter(|k| now.get(*k) != old.get(*k))
            .map(String::as_str)
            .collect();
        changed.sort();
        changed.dedup();
        panic!(
            "contract/schema.json usang (beda di: {}). Jalankan: UPDATE_SCHEMA=1 cargo test --features schema",
            if changed.is_empty() { "akar dokumen".to_owned() } else { changed.join(", ") }
        );
    }
}

/// Which definition each fixture's props must fit. `shared` is checked per prop: `auth` and
/// `errors` are the app's own.
const FIXTURES: [(&str, &str, &str); 10] = [
    ("users-index", "/props", "IndexPage"),
    ("users-index-query", "/props", "IndexPage"),
    ("users-create", "/props", "FormPage"),
    ("users-edit", "/props", "FormPage"),
    ("users-view", "/props", "ViewPage"),
    ("users-view-suspended", "/props", "ViewPage"),
    ("login", "/props", "LoginPage"),
    ("dashboard", "/props", "DashboardPage"),
    ("shared", "/panel", "Panel"),
    ("shared", "/flash", "Flash"),
];

#[test]
fn fixtures_match_schema() {
    let schema = inertia_panel::schema::contract();
    let mut errors = Vec::new();
    for (name, pointer, def) in FIXTURES {
        let fixture = read_json(&contract_dir().join(format!("fixtures/{name}.json")));
        let Some(value) = fixture.pointer(pointer) else {
            assert!(pointer == "/flash", "{name}: {pointer} hilang");
            continue;
        };
        let check = json!({ "$ref": format!("#/$defs/{def}"), "$defs": schema["$defs"] });
        let validator = jsonschema::validator_for(&check).expect("schema compiles");
        for e in validator.iter_errors(value) {
            errors.push(format!("{name}: {pointer}{}: {e}", e.instance_path()));
        }
    }
    assert!(
        errors.is_empty(),
        "fixture tidak cocok dengan skema:\n{}",
        errors.join("\n")
    );
}

#[test]
fn a_fixture_with_an_unknown_key_is_rejected() {
    let schema = inertia_panel::schema::contract();
    let check = json!({ "$ref": "#/$defs/Panel", "$defs": schema["$defs"] });
    let validator = jsonschema::validator_for(&check).unwrap();
    let mut panel = read_json(&contract_dir().join("fixtures/shared.json"))["panel"].clone();
    assert!(validator.is_valid(&panel));
    panel["brand"]["slogan"] = json!("asing");
    assert!(
        !validator.is_valid(&panel),
        "objek harus tertutup: kunci asing ditolak"
    );
}
