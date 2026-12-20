//! Custom component types, value formats and the panel's language. The Go module has the same test
//! (extensions_test.go), so both backends send these the same way.

use inertia_panel::prelude::*;
use serde_json::json;

#[test]
fn custom_types_carry_their_name_and_extra_settings() {
    let field = Field::custom("price", "money")
        .label("Harga")
        .required()
        .extra("currency", "IDR")
        .extra("decimals", 0);
    assert_eq!(
        serde_json::to_value(&field).unwrap(),
        json!({ "name": "price", "label": "Harga", "type": "money", "required": true, "extra": { "currency": "IDR", "decimals": 0 } })
    );

    let column = Column::custom("price", "money")
        .sortable()
        .extra("currency", "IDR");
    assert_eq!(
        serde_json::to_value(&column).unwrap(),
        json!({ "name": "price", "label": "Price", "type": "money", "sortable": true, "extra": { "currency": "IDR" } })
    );

    let entry = Entry::custom("stock", "progress").extra("max", 100);
    assert_eq!(
        serde_json::to_value(&entry).unwrap(),
        json!({ "name": "stock", "label": "Stock", "type": "progress", "extra": { "max": 100 } })
    );

    // Built-in types are unchanged and leave `extra` out.
    assert_eq!(
        serde_json::to_value(Field::checkbox_list("roles")).unwrap()["type"],
        "checkboxList"
    );
    assert!(serde_json::to_value(Column::text("name"))
        .unwrap()
        .get("extra")
        .is_none());
}

#[test]
fn panel_sends_its_locale_and_text_overrides() {
    let panel = Panel::new("Toko")
        .locale("id")
        .string("table.search", "Telusuri");
    let v = serde_json::to_value(&panel).unwrap();
    assert_eq!(v["locale"], "id");
    assert_eq!(v["strings"], json!({ "table.search": "Telusuri" }));

    let plain = serde_json::to_value(Panel::new("Toko")).unwrap();
    assert!(plain.get("locale").is_none() && plain.get("strings").is_none());
}

#[test]
fn formats_tell_the_browser_how_to_write_values() {
    let column = Column::text("created_at")
        .label("Dibuat")
        .sortable()
        .format(Format::date());
    assert_eq!(
        serde_json::to_value(&column).unwrap()["format"],
        json!({ "type": "date" })
    );

    let entry = Entry::text("updated_at").format(Format::datetime().style(DateStyle::Long));
    assert_eq!(
        serde_json::to_value(&entry).unwrap()["format"],
        json!({ "type": "datetime", "style": "long" })
    );

    let widget = Widget::stat("Pendapatan", 2_500_000).format(Format::money("IDR").decimals(0));
    assert_eq!(
        serde_json::to_value(&widget).unwrap(),
        json!({ "type": "stat", "label": "Pendapatan", "value": "2500000", "format": { "type": "money", "currency": "IDR", "decimals": 0 } })
    );

    assert_eq!(
        serde_json::to_value(Format::percent().decimals(1)).unwrap(),
        json!({ "type": "percent", "decimals": 1 })
    );
    assert_eq!(
        serde_json::to_value(Format::number()).unwrap(),
        json!({ "type": "number" })
    );

    let panel = serde_json::to_value(Panel::new("Toko").timezone("Asia/Jakarta")).unwrap();
    assert_eq!(panel["timezone"], "Asia/Jakarta");
}
