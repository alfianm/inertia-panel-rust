//! Compiles the schema code shown in docs/laravel-rust.md, so the guide stays in step with the crate.
//! There it sits inside `impl PanelResource` (crate inertia-panel-laravel), which needs Laravel Rust;
//! the trait itself is checked by the feature tests of a real app (see the guide's intro).

use inertia_panel::prelude::*;
use serde_json::json;

// --- src/admin/mod.rs, `Panel::layout` (the app name comes from `laravel::config()` there)

fn layout(panel: Panel) -> Panel {
    panel
        .brand(format!("{} Admin", "Lumbung"))
        .primary_color("#1f3f73")
        .dark_mode()
        .user_menu_item(MenuItem::new("Lihat toko", "/").icon("home"))
}

// --- src/admin/mod.rs, `Panel::widgets`

fn widgets(
    revenue: i64,
    revenue_before: &str,
    sold_out: u64,
    per_day: Vec<i64>,
) -> Vec<DashboardWidget> {
    let mut sold_out_stat = Widget::stat("Stok habis", sold_out).icon("alert");
    if sold_out > 0 {
        sold_out_stat = sold_out_stat.color(Color::Danger);
    }
    vec![
        Widget::stat("Pendapatan 14 hari", revenue)
            .format(Format::money("IDR").decimals(0))
            .icon("receipt")
            .description(format!("14 hari sebelumnya: {revenue_before}"))
            .into(),
        sold_out_stat.into(),
        ChartWidget::bar("Pesanan per hari", ["5/12", "6/12", "7/12"])
            .description("3 hari terakhir")
            .dataset(Dataset::new("Pesanan", per_day).color(Color::Primary))
            .into(),
        TableWidget::new("Pesanan terbaru")
            .column(Column::text("code").label("Kode"))
            .column(
                Column::text("total")
                    .format(Format::money("IDR").decimals(0))
                    .align(Align::End),
            )
            .rows([json!({ "id": "DEMO0001", "code": "DEMO0001", "total": 85000 })])
            .record_url("/pesanan/{id}")
            .empty_text("Belum ada pesanan.")
            .span(Span::Full)
            .into(),
    ]
}

// --- src/admin/products.rs, the photo and the searchable category

fn product_form(category_options_url: &str) -> Form {
    Form::new()
        .section(
            Section::new().heading("Produk").fields([
                Field::text("name").label("Nama").required(),
                Field::select("category_id")
                    .label("Kategori")
                    .required()
                    .options_url(category_options_url),
            ]),
        )
        .section(
            Section::new().heading("Foto").fields([Field::file("image")
                .label("Foto produk")
                .accept("image/png, image/jpeg, image/webp")
                .helper_text("PNG, JPG, atau WebP, paling besar 2 MB.")]),
        )
}

// --- src/admin/users.rs, the bodies of `impl PanelResource for UserResource`

fn default_query() -> Query {
    Query::new()
        .sort("created_at", Direction::Desc)
        .per_page(10)
}

fn table() -> Table {
    Table::new()
        .heading("Semua user")
        .searchable("Cari nama atau email")
        .column(
            Column::text("name")
                .label("User")
                .description("email")
                .avatar()
                .sortable(),
        )
        .column(Column::boolean("verified").label("Email terverifikasi"))
        .column(
            Column::text("created_at")
                .label("Bergabung")
                .format(Format::date())
                .sortable()
                .toggleable(),
        )
        .filter(
            Filter::select("verified")
                .label("Email")
                .options([("ya", "Terverifikasi"), ("tidak", "Belum")]),
        )
        .per_page_options([10, 25, 50])
        .empty_state(
            "Tidak ada user yang cocok",
            "Coba nama lain, atau hapus filternya.",
        )
}

fn form(op: Operation) -> Form {
    let password = match op {
        Operation::Create => Field::password("password")
            .required()
            .helper_text("Minimal 8 karakter"),
        Operation::Edit => Field::password("password")
            .label("Password baru")
            .helper_text("Kosongkan kalau tidak diganti"),
    };

    Form::new().section(
        Section::new()
            .heading("Akun")
            .description("Nama dan cara masuk")
            .columns(2)
            .fields([
                Field::text("name").label("Nama").required(),
                Field::email("email").required(),
                password,
            ]),
    )
}

fn infolist() -> Infolist {
    Infolist::new()
        .columns(3)
        .section(
            InfoSection::new()
                .columns(1)
                .span(Span::Cols(1))
                .align(Align::Center)
                .entries([
                    Entry::avatar("name"),
                    Entry::text("name").hidden_label().large(),
                ]),
        )
        .section(
            InfoSection::new()
                .heading("Detail")
                .columns(2)
                .span(Span::Cols(2))
                .entries([
                    Entry::text("email"),
                    Entry::boolean("verified")
                        .label("Status email")
                        .bool_labels("Terverifikasi", "Belum diverifikasi"),
                    Entry::text("created_at")
                        .label("Bergabung")
                        .format(Format::date().style(DateStyle::Long)),
                    Entry::text("updated_at")
                        .label("Terakhir diubah")
                        .format(Format::datetime()),
                ]),
        )
}

// --- the product table of section 5 (options come from the database there)

fn product_table(categories: Vec<SelectOption>) -> Table {
    Table::new()
        .column(
            Column::image("image")
                .label("Foto")
                .fallback_color("swatch"),
        )
        .column(
            Column::text("name")
                .label("Produk")
                .description("category")
                .sortable(),
        )
        .column(
            Column::text("price")
                .label("Harga")
                .format(Format::money("IDR").decimals(0))
                .align(Align::End)
                .sortable(),
        )
        .column(
            Column::text("stock")
                .label("Stok")
                .format(Format::number())
                .color("0", Color::Danger)
                .description("stock_note")
                .align(Align::End)
                .sortable(),
        )
        .filter(
            Filter::select("category_id")
                .label("Kategori")
                .options(categories),
        )
        .filter(
            Filter::select("stok")
                .label("Stok")
                .options([("tersedia", "Tersedia"), ("habis", "Habis")]),
        )
}

#[test]
fn guide_panel_snippets_build_the_layout_dashboard_and_product_form() {
    let panel = serde_json::to_value(layout(Panel::new("Lumbung").locale("id"))).unwrap();
    assert_eq!(panel["brand"]["name"], "Lumbung Admin");
    assert_eq!(panel["userMenu"][0]["label"], "Lihat toko");
    assert_eq!(panel["primaryColor"], "#1f3f73");

    let dashboard =
        serde_json::to_value(DashboardPage::new(PageMeta::new("Dasbor")).widgets(widgets(
            120_000,
            "Rp 0",
            2,
            vec![0, 1, 1],
        )))
        .unwrap();
    assert_eq!(dashboard["widgets"][0]["type"], "stat");
    assert_eq!(
        dashboard["widgets"][0]["description"],
        "14 hari sebelumnya: Rp 0"
    );
    assert!(dashboard["widgets"][0].get("color").is_none());
    assert_eq!(dashboard["widgets"][1]["color"], "danger");
    let calm = serde_json::to_value(widgets(0, "Rp 0", 0, vec![])).unwrap();
    assert!(calm[1].get("color").is_none());
    assert_eq!(dashboard["widgets"][2]["type"], "chart");
    assert_eq!(
        dashboard["widgets"][2]["datasets"][0]["data"],
        json!([0, 1, 1])
    );
    assert_eq!(dashboard["widgets"][3]["type"], "table");
    assert_eq!(dashboard["widgets"][3]["columnSpan"], "full");

    let form =
        serde_json::to_value(product_form("/admin/products/options?field=category_id")).unwrap();
    let category = &form["sections"][0]["fields"][1];
    assert_eq!(
        (
            category["searchable"].as_bool(),
            category["optionsUrl"].as_str()
        ),
        (
            Some(true),
            Some("/admin/products/options?field=category_id")
        )
    );
    assert_eq!(form["sections"][1]["fields"][0]["type"], "file");
    let products = serde_json::to_value(product_table(vec![])).unwrap();
    assert_eq!(
        (
            products["columns"][0]["type"].as_str(),
            products["columns"][0]["fallbackColor"].as_str()
        ),
        (Some("image"), Some("swatch"))
    );
    let stock = &products["columns"][3];
    assert_eq!(
        (
            stock["type"].as_str(),
            stock["colors"]["0"].as_str(),
            stock["description"].as_str()
        ),
        (Some("text"), Some("danger"), Some("stock_note"))
    );
    let photo = serde_json::to_value(
        Entry::image("image")
            .label("Foto produk")
            .placeholder("Belum ada foto, kartu toko memakai warna ini")
            .fallback_color("swatch"),
    )
    .unwrap();
    assert_eq!(
        (photo["type"].as_str(), photo["fallbackColor"].as_str()),
        (Some("image"), Some("swatch"))
    );
}

#[test]
fn guide_snippets_build_valid_pages() {
    let full_url = "https://example.com/admin/users?search=ri&sort=password&filters%5Bverified%5D=ya&filters%5Brole%5D=Admin&perPage=25";
    let q = Query::from_url(full_url, default_query())
        .allow_sort(&["name", "created_at"], ("created_at", Direction::Desc))
        .allow_per_page(&[10, 25, 50])
        .allow_filters(&["verified"]);
    assert_eq!(
        (
            q.search.as_str(),
            q.sort.as_deref(),
            q.is_desc(),
            q.per_page,
            q.filter("verified"),
            q.filter("role")
        ),
        ("ri", Some("created_at"), true, 25, Some("ya"), None)
    );

    // What inertia-panel-laravel adds around the guide's schemas.
    let resource = Resource::new("users", "User", "Users", "/admin/users");
    let data = vec![
        json!({ "id": 1, "name": "Rina", "email": "rina@contoh.id", "verified": true, "created_at": "2026-12-05T03:00:00Z" }),
    ];
    let index = IndexPage::new(
        resource.clone(),
        PageMeta::new("Users").current("Users"),
        table().record_url(resource.urls.view.clone().unwrap_or_default()),
        q,
        Records::new(data, PageInfo::new(1, 1, 25)),
    )
    .widget(
        Widget::stat("Total user", 1)
            .color(Color::Primary)
            .icon("users"),
    );
    let v = serde_json::to_value(&index).unwrap();
    assert_eq!(v["resource"]["urls"]["actions"], "/admin/users/actions");
    assert_eq!(v["records"]["meta"]["total"], 1);
    assert_eq!(v["table"]["filters"][0]["options"][0]["value"], "ya");
    assert_eq!(v["table"]["columns"][2]["format"]["type"], "date");

    let create = FormPage::create(
        resource.clone(),
        PageMeta::new("User baru")
            .link("Users", "/admin/users")
            .current("Baru"),
        form(Operation::Create)
            .submit_to(Method::Post, "/admin/users")
            .submit_label("Buat user"),
        json!({ "name": "", "email": "", "password": "" }),
    );
    assert_eq!(create.component(), "admin/resources/create");

    let view_url = resource.view_url(1);
    let edit = FormPage::edit(
        resource.clone(),
        PageMeta::new("Ubah Rina")
            .link("Users", "/admin/users")
            .link("Rina", &view_url)
            .current("Ubah"),
        form(Operation::Edit).submit_to(Method::Put, &view_url),
        json!({ "name": "Rina", "email": "rina@contoh.id", "password": "" }),
    );
    let v = serde_json::to_value(&edit).unwrap();
    assert_eq!(v["form"]["method"], "put");
    assert_eq!(
        v["form"]["sections"][0]["fields"][2]["label"],
        "Password baru"
    );

    let view = ViewPage::new(
        resource,
        PageMeta::new("Rina")
            .subtitle("rina@contoh.id")
            .link("Users", "/admin/users")
            .current("Rina"),
        infolist(),
        json!({ "id": 1, "name": "Rina", "email": "rina@contoh.id", "verified": true, "created_at": "2026-12-05T03:00:00Z", "updated_at": "2026-12-05T03:00:00Z" }),
    );
    assert_eq!(
        serde_json::to_value(&view).unwrap()["infolist"]["sections"][1]["entries"][2]["format"]
            ["style"],
        "long"
    );

    let products =
        serde_json::to_value(product_table(vec![SelectOption::new("3", "Kopi")])).unwrap();
    assert_eq!(products["columns"][1]["name"], "name");
    assert_eq!(products["columns"][2]["format"]["currency"], "IDR");
    assert_eq!(products["filters"][0]["options"][0]["value"], "3");
}
