//! "Needs a look": filter options marked for attention, the counts a table sends for them, and the
//! dashboard widget that gathers them. The Go module checks the same names (extensions_test.go).

use inertia_panel::prelude::*;
use serde_json::json;

#[test]
fn filter_marks_are_not_sent() {
    let filter = Filter::select("stok")
        .options([("habis", "Habis")])
        .attention("habis", Color::Danger);
    assert_eq!(filter.attention.get("habis"), Some(&Color::Danger));
    assert!(serde_json::to_value(&filter)
        .unwrap()
        .get("attention")
        .is_none());
}

#[test]
fn table_sends_attention_items() {
    let table = Table::new().attention_items([AttentionItem::new(
        "stok",
        "habis",
        "Habis",
        1,
        Color::Danger,
    )]);
    assert_eq!(
        serde_json::to_value(&table).unwrap()["attention"],
        json!([{ "filter": "stok", "value": "habis", "label": "Habis", "count": 1, "color": "danger" }])
    );
    assert!(serde_json::to_value(Table::new())
        .unwrap()
        .get("attention")
        .is_none());
}

#[test]
fn attention_widget_has_type_heading_and_items() {
    assert_eq!(
        serde_json::to_value(DashboardWidget::attention("Perlu dilihat")).unwrap(),
        json!({ "type": "attention", "heading": "Perlu dilihat", "items": [] })
    );

    let entry = AttentionEntry {
        resource: "Produk".into(),
        url: "/admin/products?filters[stok]=habis".into(),
        item: AttentionItem::new("stok", "habis", "Habis", 1, Color::Danger),
    };
    let widget = AttentionWidget::new("Perlu dilihat").items([entry]);
    assert_eq!(
        serde_json::to_value(DashboardWidget::from(widget)).unwrap()["items"],
        json!([{ "resource": "Produk", "url": "/admin/products?filters[stok]=habis",
                 "filter": "stok", "value": "habis", "label": "Habis", "count": 1, "color": "danger" }])
    );
}
