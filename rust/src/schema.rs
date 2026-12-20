//! The JSON Schema of every page's props, made from the types in this crate. It is saved as
//! `contract/schema.json`, and the React and Go tests check their own types against it.

use crate::{DashboardPage, Flash, FormPage, IndexPage, LoginPage, Panel, SelectOption, ViewPage};
use schemars::generate::SchemaSettings;
use serde_json::{json, Map, Value};

/// The schema document: `{"$schema", "$defs"}`, one definition per type, named as in Rust.
pub fn contract() -> Value {
    let mut generator = SchemaSettings::draft2020_12()
        .for_serialize()
        .into_generator();
    generator.subschema_for::<IndexPage>();
    generator.subschema_for::<FormPage>();
    generator.subschema_for::<ViewPage>();
    generator.subschema_for::<DashboardPage>();
    generator.subschema_for::<LoginPage>();
    generator.subschema_for::<Panel>();
    generator.subschema_for::<Flash>();
    generator.subschema_for::<SelectOption>();
    let mut defs: Map<String, Value> = generator.take_definitions(true).into_iter().collect();
    defs.values_mut().for_each(tighten);
    json!({ "$schema": "https://json-schema.org/draft/2020-12/schema", "$defs": defs })
}

/// A record: any fields, plus the ones React reads itself. `id` names it in URLs (`{id}`) and
/// bulk actions; `_actions` limits its row actions, `_title` names it for screen readers and
/// `_tone` colors the line beside it.
pub(crate) struct Row;

impl schemars::JsonSchema for Row {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Row".into()
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        let color = generator.subschema_for::<crate::Color>();
        schemars::json_schema!({
            "type": "object",
            "properties": {
                "id": { "type": ["string", "integer"] },
                "_actions": { "type": "array", "items": { "type": "string" } },
                "_title": { "type": "string" },
                "_tone": color,
            },
            "required": ["id"],
            "additionalProperties": true,
        })
    }
}

/// Says what serialization really sends: a field that is skipped when empty is left out, never
/// `null`, and an object has exactly the fields of its type. Free maps (`additionalProperties:
/// true`) stay open.
fn tighten(schema: &mut Value) {
    match schema {
        Value::Object(object) => {
            if let Some(Value::Object(properties)) = object.get("properties") {
                let required: Vec<&Value> = object
                    .get("required")
                    .and_then(Value::as_array)
                    .map(|r| r.iter().collect())
                    .unwrap_or_default();
                let optional: Vec<String> = properties
                    .keys()
                    .filter(|k| !required.contains(&&Value::String((*k).clone())))
                    .cloned()
                    .collect();
                let properties = object
                    .get_mut("properties")
                    .and_then(Value::as_object_mut)
                    .unwrap();
                for key in optional {
                    drop_null(properties.get_mut(&key).unwrap());
                }
                object
                    .entry("additionalProperties")
                    .or_insert(Value::Bool(false));
            }
            object.values_mut().for_each(tighten);
        }
        Value::Array(items) => items.iter_mut().for_each(tighten),
        _ => {}
    }
}

fn drop_null(schema: &mut Value) {
    let Some(object) = schema.as_object_mut() else {
        return;
    };
    if let Some(Value::Array(types)) = object.get_mut("type") {
        types.retain(|t| t != "null");
        if types.len() == 1 {
            let only = types.remove(0);
            object.insert("type".into(), only);
        }
    }
    if let Some(Value::Array(any_of)) = object.get("anyOf") {
        let rest: Vec<Value> = any_of
            .iter()
            .filter(|s| **s != json!({ "type": "null" }))
            .cloned()
            .collect();
        if rest.len() == 1 && object.len() == 1 {
            *schema = rest.into_iter().next().unwrap();
        } else {
            object.insert("anyOf".into(), Value::Array(rest));
        }
    }
}
