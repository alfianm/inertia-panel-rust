use inertia_panel::{Field, FieldType, Form};
use serde_json::{Map, Value, json};

/// Starting values for every field of a create form: each field's
/// [`default_value`](inertia_panel::Field::default_value), or empty.
pub fn blank_values(form: &Form) -> Value {
    let mut values = Map::new();
    for field in form.sections.iter().flat_map(|s| &s.fields) {
        let value = field.default_value.clone().unwrap_or_else(|| blank(field));
        values.insert(field.name.clone(), value);
    }
    Value::Object(values)
}

/// The record's values for the form's fields only, so the form never sends back other columns.
/// Passwords always start empty.
pub fn edit_values(form: &Form, record: &Value) -> Value {
    let mut values = Map::new();
    for field in form.sections.iter().flat_map(|s| &s.fields) {
        let value = match (&field.kind, record.get(&field.name)) {
            (FieldType::Password, _) | (_, None | Some(Value::Null)) => blank(field),
            (_, Some(value)) => value.clone(),
        };
        values.insert(field.name.clone(), value);
    }
    Value::Object(values)
}

/// The record as React gets it: `id` is always the model's key, which the panel's URLs, selection
/// and actions use, even when the key column has another name.
pub(crate) fn with_id(mut record: Value, key: Value) -> Value {
    if let Value::Object(fields) = &mut record {
        fields.insert("id".into(), key);
    }
    record
}

fn blank(field: &Field) -> Value {
    match field.kind {
        FieldType::Toggle => json!(false),
        // A file field with `multiple` holds a list.
        FieldType::File if field.multiple => json!([]),
        // An empty number field sends null, which `required` reports, rather than "".
        FieldType::Number | FieldType::File => Value::Null,
        FieldType::Tags | FieldType::CheckboxList => json!([]),
        _ if field.multiple => json!([]),
        _ => json!(""),
    }
}

#[cfg(test)]
mod tests {
    use super::{blank_values, edit_values, with_id};
    use inertia_panel::{Field, Form, Section};
    use serde_json::json;

    fn form() -> Form {
        Form::new().section(Section::new().fields([
            Field::text("name"),
            Field::number("price"),
            Field::toggle("active"),
            Field::tags("labels"),
            Field::password("password"),
            Field::custom("swatch", "color"),
        ]))
    }

    #[test]
    fn a_row_is_named_by_its_key_whatever_the_key_column() {
        assert_eq!(
            with_id(json!({ "code": "KAOS-M", "name": "Kaos" }), json!("KAOS-M")),
            json!({ "code": "KAOS-M", "name": "Kaos", "id": "KAOS-M" })
        );
        // The key wins over a field of the record that happens to be called `id`.
        assert_eq!(
            with_id(json!({ "id": 7, "code": "A" }), json!("A")),
            json!({ "id": "A", "code": "A" })
        );
        assert_eq!(with_id(json!(null), json!(1)), json!(null));
    }

    #[test]
    fn a_create_form_starts_with_the_default_values() {
        let form = Form::fields([
            Field::toggle("active").default_value(true),
            Field::number("discount").default_value(10),
            Field::text("code"),
        ]);
        assert_eq!(
            blank_values(&form),
            json!({ "active": true, "discount": 10, "code": "" })
        );
        // An edit form shows the record, not the defaults.
        assert_eq!(
            edit_values(
                &form,
                &json!({ "active": false, "discount": null, "code": "A" })
            ),
            json!({ "active": false, "discount": null, "code": "A" })
        );
    }

    #[test]
    fn an_edit_form_gives_multiple_files_a_list() {
        let form = Form::fields([Field::file("photos").multiple()]);
        assert_eq!(blank_values(&form), json!({ "photos": [] }));
        assert_eq!(
            edit_values(&form, &json!({ "photos": null })),
            json!({ "photos": [] })
        );
        assert_eq!(
            edit_values(&form, &json!({ "photos": ["/s/a.jpg"] })),
            json!({ "photos": ["/s/a.jpg"] })
        );
    }

    #[test]
    fn a_create_form_starts_empty() {
        assert_eq!(
            blank_values(&form()),
            json!({ "name": "", "price": null, "active": false, "labels": [], "password": "", "swatch": "" })
        );
    }

    #[test]
    fn an_edit_form_takes_only_its_fields_and_never_the_password() {
        let record = json!({ "id": 1, "name": "Kopi", "price": 85000, "active": null, "password": "secret", "swatch": "#6b4226" });
        assert_eq!(
            edit_values(&form(), &record),
            json!({ "name": "Kopi", "price": 85000, "active": false, "labels": [], "password": "", "swatch": "#6b4226" })
        );
    }
}
