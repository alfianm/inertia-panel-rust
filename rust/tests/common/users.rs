//! The Users resource used by the examples, the tests and the JSON fixtures.
//! In a real app the rows come from your database; everything else stays the same.

#![allow(dead_code)]

use inertia_panel::prelude::*;
use serde_json::{json, Value};

pub struct User {
    pub id: u64,
    pub name: &'static str,
    pub email: &'static str,
    pub role: &'static str,
    pub status: &'static str,
    pub verified: bool,
    pub last_active: &'static str,
    pub joined_at: &'static str,
    pub bio: &'static str,
    pub skills: Vec<&'static str>,
    pub signins: u32,
    pub edits: u32,
}

pub fn demo_users() -> Vec<User> {
    let rows: [(
        u64,
        &str,
        &str,
        &str,
        &str,
        bool,
        &str,
        &str,
        &str,
        Vec<&str>,
        u32,
        u32,
    ); 10] = [
        (
            1,
            "Rina Wulandari",
            "rina@contoh.id",
            "Admin",
            "Active",
            true,
            "2 minutes ago",
            "2025-02-11",
            "Runs the support team and the weekly reports.",
            vec!["Customer support", "Reporting"],
            86,
            1204,
        ),
        (
            2,
            "Budi Santoso",
            "budi@contoh.id",
            "Editor",
            "Active",
            true,
            "1 hour ago",
            "2025-04-03",
            "",
            vec!["Copywriting"],
            64,
            860,
        ),
        (
            3,
            "Maya Putri",
            "maya@contoh.id",
            "Viewer",
            "Invited",
            false,
            "Never",
            "2026-12-02",
            "",
            vec![],
            0,
            0,
        ),
        (
            4,
            "Andi Pratama",
            "andi@contoh.id",
            "Editor",
            "Suspended",
            false,
            "12 Nov 2026",
            "2026-01-15",
            "",
            vec!["Data entry"],
            12,
            145,
        ),
        (
            5,
            "Sari Lestari",
            "sari@contoh.id",
            "Viewer",
            "Active",
            true,
            "Yesterday",
            "2026-06-02",
            "",
            vec![],
            41,
            310,
        ),
        (
            6,
            "Dimas Ramadhan",
            "dimas@contoh.id",
            "Admin",
            "Active",
            true,
            "Today, 08:12",
            "2024-11-28",
            "Owns billing and roles.",
            vec!["Billing", "Security"],
            93,
            1530,
        ),
        (
            7,
            "Laras Anggraini",
            "laras@contoh.id",
            "Viewer",
            "Active",
            true,
            "3 days ago",
            "2026-11-30",
            "",
            vec![],
            22,
            96,
        ),
        (
            8,
            "Yoga Saputra",
            "yoga@contoh.id",
            "Editor",
            "Active",
            true,
            "Today, 10:40",
            "2025-08-19",
            "",
            vec!["Job postings"],
            57,
            702,
        ),
        (
            9,
            "Fitri Handayani",
            "fitri@contoh.id",
            "Viewer",
            "Invited",
            false,
            "Never",
            "2026-12-01",
            "",
            vec![],
            0,
            0,
        ),
        (
            10,
            "Hendra Wijaya",
            "hendra@contoh.id",
            "Admin",
            "Active",
            true,
            "5 hours ago",
            "2025-01-09",
            "",
            vec!["Logistics"],
            70,
            1108,
        ),
    ];
    rows.into_iter()
        .map(|r| User {
            id: r.0,
            name: r.1,
            email: r.2,
            role: r.3,
            status: r.4,
            verified: r.5,
            last_active: r.6,
            joined_at: r.7,
            bio: r.8,
            skills: r.9,
            signins: r.10,
            edits: r.11,
        })
        .collect()
}

pub fn resource() -> Resource {
    Resource::new("users", "User", "Users", "/admin/users")
}

pub fn fmt_date(iso: &str) -> String {
    const M: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let p: Vec<&str> = iso.split('-').collect();
    if p.len() != 3 {
        return iso.to_string();
    }
    let month: usize = p[1].parse().unwrap_or(1);
    let day: u32 = p[2].parse().unwrap_or(1);
    format!("{} {} {}", day, M[month.clamp(1, 12) - 1], p[0])
}

pub fn thousands(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn role_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("Admin", "Admin").description("Everything, including billing and roles"),
        SelectOption::new("Editor", "Editor").description("Creates and edits records"),
        SelectOption::new("Viewer", "Viewer").description("Read-only access"),
    ]
}

fn delete_modal(heading: &str) -> Modal {
    Modal::new(heading)
        .description("They lose access right away. Records they created stay.")
        .submit_label("Delete")
        .submit_color(Color::Danger)
}

pub fn default_query() -> Query {
    Query::new().sort("joined", Direction::Desc).per_page(5)
}

pub fn table() -> Table {
    Table::new()
        .heading("All users")
        .searchable("Search name or email")
        .column(
            Column::text("name")
                .label("User")
                .description("email")
                .avatar()
                .sortable(),
        )
        .column(
            Column::badge("role")
                .sortable()
                .color("Admin", Color::Primary)
                .color("Editor", Color::Info)
                .color("Viewer", Color::Gray),
        )
        .column(
            Column::badge("status")
                .color("Active", Color::Success)
                .color("Invited", Color::Warning)
                .color("Suspended", Color::Danger),
        )
        .column(
            Column::boolean("verified")
                .label("Email verified")
                .toggleable(),
        )
        .column(
            Column::text("last_active")
                .label("Last active")
                .toggleable(),
        )
        .column(Column::text("joined").sortable().toggleable())
        .filter(Filter::select("role").options(["Admin", "Editor", "Viewer"]))
        .filter(
            Filter::select("status")
                .options(["Active", "Invited", "Suspended"])
                .attention("Suspended", Color::Danger),
        )
        .record_action(Action::new("view").url("/admin/users/{id}"))
        .record_action(
            Action::new("edit")
                .color(Color::Gray)
                .url("/admin/users/{id}/edit"),
        )
        .record_action(
            Action::new("delete")
                .color(Color::Danger)
                .requires_confirmation()
                .modal(delete_modal("Delete this user?")),
        )
        .bulk_action(
            Action::new("export")
                .icon("download")
                .url("/admin/users/actions/export/download")
                .download(),
        )
        .bulk_action(
            Action::new("delete")
                .label("Delete selected")
                .color(Color::Danger)
                .requires_confirmation()
                .modal(delete_modal("Delete the selected users?")),
        )
        .per_page_options([5, 10, 25])
        .empty_state("No users match", "Try another name, or clear the filters.")
        .record_url("/admin/users/{id}")
}

/// `GET /admin/users`
pub fn index_page(all: &[User], query: Query) -> IndexPage {
    let q = query
        .allow_sort(&["name", "role", "joined"], ("joined", Direction::Desc))
        .allow_per_page(&[5, 10, 25])
        .allow_filters(&["role", "status"]);

    // In a real handler this is a database query with WHERE, ORDER BY, LIMIT and OFFSET.
    let needle = q.search.to_lowercase();
    let mut rows: Vec<&User> = all
        .iter()
        .filter(|u| {
            needle.is_empty()
                || u.name.to_lowercase().contains(&needle)
                || u.email.contains(&needle)
        })
        .filter(|u| q.filter("role").map_or(true, |r| u.role == r))
        .filter(|u| q.filter("status").map_or(true, |s| u.status == s))
        .collect();
    match q.sort.as_deref() {
        Some("name") => rows.sort_by(|a, b| a.name.cmp(b.name)),
        Some("role") => rows.sort_by(|a, b| a.role.cmp(b.role)),
        _ => rows.sort_by(|a, b| a.joined_at.cmp(b.joined_at)),
    }
    if q.is_desc() {
        rows.reverse();
    }
    let data: Vec<Value> = rows
        .iter()
        .map(|u| {
            let mut row = json!({
                "id": u.id, "name": u.name, "email": u.email, "role": u.role, "status": u.status,
                "verified": u.verified, "last_active": u.last_active, "joined": fmt_date(u.joined_at),
            });
            // A red line beside the rows the "Needs a look" chip counts.
            if u.status == "Suspended" {
                row["_tone"] = json!(Color::Danger);
            }
            row
        })
        .collect();
    let records = Records::from_rows(data, q.page, q.per_page);

    let count = |s: &str| all.iter().filter(|u| u.status == s).count();
    let page = PageMeta::new("Users")
        .subtitle("Everyone who can sign in to this panel")
        .current("Users")
        .action(
            Action::new("invite")
                .label("Invite users")
                .color(Color::Gray)
                .icon("mail")
                .modal(
                    Modal::new("Invite people")
                        .description("Each person gets an email with a link to set a password.")
                        .form(Form::fields([
                            Field::tags("emails")
                                .label("Email addresses")
                                .required()
                                .placeholder("name@company.com, then Enter"),
                            Field::select("role").required().options(role_options()),
                        ]))
                        .submit_label("Send invites"),
                ),
        )
        .action(
            Action::new("create")
                .label("New user")
                .color(Color::Primary)
                .icon("plus")
                .url("/admin/users/create"),
        );

    // Counted over all users, not only the ones the search and filters left.
    let table = table().attention_items([AttentionItem::new(
        "status",
        "Suspended",
        "Suspended",
        count("Suspended") as u64,
        Color::Danger,
    )]);
    IndexPage::new(resource(), page, table, q, records)
        .widget(
            Widget::stat("Total users", all.len())
                .description("Can sign in or are invited")
                .color(Color::Primary)
                .icon("users"),
        )
        .widget(
            Widget::stat("Active", count("Active"))
                .description("Signed in at least once")
                .color(Color::Success)
                .icon("activity"),
        )
        .widget(
            Widget::stat("Invited", count("Invited"))
                .description("Waiting to accept")
                .color(Color::Warning)
                .icon("mail"),
        )
        .widget(
            Widget::stat("Suspended", count("Suspended"))
                .description("Can’t sign in until reactivated")
                .color(Color::Danger)
                .icon("ban"),
        )
}

pub fn form(op: Operation, cancel_url: &str, submit: (Method, String)) -> Form {
    let password = match op {
        Operation::Create => Field::password("password")
            .required()
            .helper_text("At least 8 characters"),
        Operation::Edit => Field::password("password")
            .label("New password")
            .helper_text("Leave empty to keep the current password"),
    };
    let mut access = vec![
        Field::select("role").required().options(role_options()),
        Field::radio("status").options(["Active", "Suspended"]),
        Field::select("manager_id")
            .label("Manager")
            .options_url("/admin/users/options?field=manager_id"),
    ];
    if op == Operation::Create {
        access.push(
            Field::toggle("welcome")
                .label("Send welcome email")
                .helper_text("They get a link to set a password"),
        );
    }
    Form::new()
        .columns(3)
        .section(
            Section::new()
                .heading("Account")
                .description("Who this is and how they sign in")
                .columns(2)
                .span(Span::Cols(2))
                .fields([
                    Field::text("name").label("Full name").required(),
                    Field::email("email").required(),
                    password,
                    Field::tel("phone").placeholder("0812 3456 7890"),
                ]),
        )
        .section(
            Section::new()
                .heading("Access")
                .columns(1)
                .span(Span::Cols(1))
                .fields(access),
        )
        .section(
            Section::new()
                .heading("Profile")
                .description("Shown on their profile page")
                .columns(2)
                .span(Span::Cols(2))
                .fields([
                    Field::textarea("bio")
                        .rows(3)
                        .max_length(200)
                        .span(Span::Full),
                    Field::tags("skills").placeholder("Type, then press Enter"),
                    Field::select("timezone").label("Time zone").options([
                        "Asia/Jakarta",
                        "Asia/Makassar",
                        "Asia/Jayapura",
                    ]),
                ]),
        )
        .section(
            Section::new()
                .heading("Photo")
                .columns(1)
                .span(Span::Cols(1))
                .fields([
                    Field::file("avatar")
                        .accept("image/png, image/jpeg")
                        .helper_text("PNG or JPG, up to 2 MB"),
                    Field::file("documents")
                        .multiple()
                        .accept("application/pdf")
                        .max_files(5)
                        .max_size(5120),
                ]),
        )
        .submit_to(submit.0, submit.1)
        .submit_label(if op == Operation::Create {
            "Create user"
        } else {
            "Save changes"
        })
        .cancel("Cancel", cancel_url)
}

fn delete_action(r: &Resource, u: &User) -> Action {
    Action::new("delete")
        .color(Color::Danger)
        .icon("trash")
        .url(r.view_url(u.id))
        .method(Method::Delete)
        .requires_confirmation()
        .modal(delete_modal("Delete this user?"))
}

/// `GET /admin/users/create`
pub fn create_page() -> FormPage {
    let r = resource();
    let page = PageMeta::new("Create user")
        .subtitle("They can sign in once you save")
        .link("Users", "/admin/users")
        .current("Create");
    let values = json!({
        "name": "", "email": "", "password": "", "phone": "", "role": "", "status": "Active", "manager_id": null,
        "welcome": true, "bio": "", "skills": [], "timezone": "Asia/Jakarta", "documents": [],
    });
    FormPage::create(
        r,
        page,
        form(
            Operation::Create,
            "/admin/users",
            (Method::Post, "/admin/users".into()),
        ),
        values,
    )
}

/// `GET /admin/users/{id}/edit`
pub fn edit_page(u: &User) -> FormPage {
    let r = resource();
    let page = PageMeta::new(format!("Edit {}", u.name))
        .subtitle(u.email)
        .link("Users", "/admin/users")
        .link(u.name, r.view_url(u.id))
        .current("Edit")
        .action(
            Action::new("view")
                .color(Color::Gray)
                .icon("eye")
                .url(r.view_url(u.id)),
        )
        .action(delete_action(&r, u));
    let values = json!({
        "name": u.name, "email": u.email, "password": "", "phone": "", "role": u.role,
        "status": if u.status == "Suspended" { "Suspended" } else { "Active" }, "manager_id": 6,
        "bio": u.bio, "skills": u.skills, "timezone": "Asia/Jakarta",
        "documents": [format!("/storage/users/{}/contract.pdf", u.id)],
    });
    let view = r.view_url(u.id);
    FormPage::edit(
        r,
        page,
        form(Operation::Edit, &view, (Method::Put, view.clone())),
        values,
    )
}

/// `GET /admin`
pub fn dashboard_page(all: &[User]) -> DashboardPage {
    let count = |s: &str| all.iter().filter(|u| u.status == s).count();
    let newest: Vec<Value> = {
        let mut by_join: Vec<&User> = all.iter().collect();
        by_join.sort_by(|a, b| b.joined_at.cmp(a.joined_at));
        by_join
            .iter()
            .take(3)
            .map(|u| json!({ "id": u.id, "avatar": format!("/storage/avatars/{}.jpg", u.id), "name": u.name, "role": u.role, "joined": u.joined_at }))
            .collect()
    };
    DashboardPage::new(PageMeta::new("Dashboard"))
        .widget(Widget::stat("Total users", all.len()).icon("users"))
        .widget(Widget::stat("Active", count("Active")).icon("activity"))
        .widget(AttentionWidget::new("Needs a look").items([AttentionEntry {
            resource: "Users".into(),
            url: "/admin/users?filters[status]=Suspended".into(),
            item: AttentionItem::new(
                "status",
                "Suspended",
                "Suspended",
                count("Suspended") as u64,
                Color::Danger,
            ),
        }]))
        .widget(
            ChartWidget::bar(
                "Sign-ins",
                ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
            )
            .description("This week")
            .dataset(Dataset::new("Sign-ins", [12, 19, 8, 15, 22, 4, 6]).color(Color::Primary))
            .dataset(Dataset::new("Failed", [1, 0, 2, 0, 3, 0, 0]).color(Color::Danger)),
        )
        .widget(
            ChartWidget::line("Revenue", ["Jul", "Aug", "Sep", "Oct", "Nov", "Dec"])
                .format(Format::money("IDR").decimals(0))
                .dataset(Dataset::new(
                    "Revenue",
                    [
                        1_250_000.5,
                        980_000.0,
                        1_430_000.0,
                        1_610_000.0,
                        1_520_000.0,
                        1_890_000.0,
                    ],
                )),
        )
        .widget(
            TableWidget::new("Newest users")
                .column(Column::image("avatar").label("Photo"))
                .column(Column::text("name"))
                .column(Column::badge("role").color("Admin", Color::Primary))
                .column(Column::text("joined").format(Format::date()))
                .rows(newest)
                .record_url("/admin/users/{id}")
                .empty_text("No users yet")
                .action(
                    Action::new("all")
                        .label("All users")
                        .color(Color::Gray)
                        .url("/admin/users"),
                )
                .span(Span::Full),
        )
}

/// `GET /admin/login`
pub fn login_page() -> LoginPage {
    let form = Form::new()
        .section(Section::new().fields([
            Field::email("email").required(),
            Field::password("password").required(),
            Field::toggle("remember").label("Remember me"),
        ]))
        .submit_to(Method::Post, "/admin/login")
        .submit_label("Sign in");
    LoginPage::new(
        "Sign in",
        form,
        json!({ "email": "", "password": "", "remember": false }),
    )
    .description("Use your admin account.")
}

/// `GET /admin/users/{id}`
pub fn view_page(u: &User) -> ViewPage {
    let r = resource();
    let status_action = if u.status == "Suspended" {
        Action::new("reactivate")
            .color(Color::Success)
            .icon("check")
            .url(format!("/admin/users/{}/reactivate", u.id))
            .method(Method::Post)
            .requires_confirmation()
            .modal(
                Modal::new(format!("Reactivate {}?", u.name))
                    .description("They can sign in again right away.")
                    .submit_label("Reactivate"),
            )
    } else {
        Action::new("suspend")
            .color(Color::Warning)
            .icon("ban")
            .url(format!("/admin/users/{}/suspend", u.id))
            .method(Method::Post)
            .modal(
                Modal::new(format!("Suspend {}?", u.name))
                    .description("They are signed out and can’t sign in until you reactivate them.")
                    .form(Form::fields([Field::select("reason").required().options(
                        [
                            "Policy violation",
                            "Requested by the user",
                            "Unpaid invoice",
                        ],
                    )]))
                    .submit_label("Suspend")
                    .submit_color(Color::Warning),
            )
    };
    let page = PageMeta::new(u.name)
        .subtitle(u.email)
        .link("Users", "/admin/users")
        .current(u.name)
        .action(
            Action::new("edit")
                .color(Color::Primary)
                .icon("pencil")
                .url(r.edit_url(u.id)),
        )
        .action(status_action)
        .action(delete_action(&r, u));

    let role_colors = |e: Entry| {
        e.color_for("Admin", Color::Primary)
            .color_for("Editor", Color::Info)
            .color_for("Viewer", Color::Gray)
    };
    let infolist = Infolist::new()
        .columns(3)
        .section(
            InfoSection::new()
                .columns(2)
                .span(Span::Cols(1))
                .align(Align::Center)
                .entries([
                    Entry::avatar("name").span(Span::Full),
                    Entry::text("name").hidden_label().large().span(Span::Full),
                    role_colors(Entry::badge("role").hidden_label().span(Span::Full)),
                    Entry::stat("signins")
                        .label("Sign-ins, 30 days")
                        .color(Color::Primary)
                        .icon("login"),
                    Entry::stat("edits")
                        .label("Records edited")
                        .color(Color::Info)
                        .icon("pencil"),
                ]),
        )
        .section(
            InfoSection::new()
                .heading("Details")
                .columns(2)
                .span(Span::Cols(2))
                .entries([
                    Entry::text("email"),
                    Entry::text("phone").placeholder("Not added"),
                    Entry::badge("status")
                        .color_for("Active", Color::Success)
                        .color_for("Invited", Color::Warning)
                        .color_for("Suspended", Color::Danger),
                    Entry::boolean("verified")
                        .label("Email")
                        .bool_labels("Verified", "Not verified"),
                    Entry::text("timezone").label("Time zone"),
                    Entry::text("joined"),
                    Entry::tags("skills").span(Span::Full),
                    Entry::text("bio")
                        .placeholder("No bio yet")
                        .span(Span::Full),
                ]),
        )
        .section(
            InfoSection::new()
                .heading("Access")
                .description(format!("What the {} role allows", u.role))
                .columns(1)
                .span(Span::Cols(1))
                .entries([Entry::key_value("access")
                    .hidden_label()
                    .headers("Area", "Access")
                    .color_for("Full access", Color::Success)
                    .color_for("Can edit", Color::Primary)
                    .color_for("View only", Color::Info)
                    .color_for("No access", Color::Gray)]),
        )
        .section(
            InfoSection::new()
                .heading("Recent activity")
                .columns(1)
                .span(Span::Cols(2))
                .entries([Entry::repeatable("activity").hidden_label()]),
        );

    let levels: [&str; 4] = match u.role {
        "Admin" => ["Full access", "Full access", "Full access", "Full access"],
        "Editor" => ["View only", "View only", "Can edit", "No access"],
        _ => ["View only", "No access", "View only", "No access"],
    };
    let access: Vec<Value> = ["Dashboards", "Users", "Invoices", "Settings"]
        .iter()
        .zip(levels)
        .map(|(k, v)| json!({ "key": k, "value": v }))
        .collect();
    let activity = if u.status == "Invited" {
        json!([{ "title": "Invitation sent", "description": "By Rina Wulandari, expires in 7 days", "meta": fmt_date(u.joined_at), "color": "warning" }])
    } else {
        json!([
            { "title": "Published a job posting", "description": "Junior Web Developer", "meta": "Today, 10:24", "color": "primary" },
            { "title": "Edited an invoice", "description": "INV-0412 for PT Contoh Teknologi", "meta": "Yesterday, 16:05", "color": "info" },
            { "title": "Signed in", "description": "Chrome on Windows, Jakarta", "meta": "28 Nov, 08:58", "color": "success" },
        ])
    };
    let record = json!({
        "id": u.id, "name": u.name, "email": u.email, "phone": "", "role": u.role, "status": u.status,
        "verified": u.verified, "timezone": "Asia/Jakarta", "joined": fmt_date(u.joined_at), "skills": u.skills,
        "bio": u.bio, "signins": u.signins.to_string(), "edits": thousands(u.edits), "access": access, "activity": activity,
    });
    ViewPage::new(r, page, infolist, record)
}

/// Shared prop `panel`, normally built in your Inertia middleware.
pub fn panel(user_count: usize) -> Panel {
    Panel::new("Panel")
        .dark_mode()
        .primary_color("#0f766e")
        .group(
            NavGroup::new("Dashboards")
                .item(NavItem::new("eCommerce", "/admin").icon("home"))
                .item(NavItem::new("CRM", "/admin/crm").icon("chart"))
                .item(NavItem::new("Logistics", "/admin/logistics").icon("truck"))
                .item(NavItem::new("Academy", "/admin/academy").icon("book")),
        )
        .group(
            NavGroup::new("Apps and pages")
                .item(
                    NavItem::new("Users", "/admin/users")
                        .icon("users")
                        .badge(user_count)
                        .active(true),
                )
                .item(NavItem::new("Roles", "/admin/roles").icon("shield"))
                .item(NavItem::new("Invoices", "/admin/invoices").icon("receipt"))
                .item(NavItem::new("Settings", "/admin/settings").icon("settings")),
        )
        .user_menu_item(MenuItem::new("My profile", "/admin/profile").icon("user"))
        .user_menu_item(MenuItem::new("Settings", "/admin/settings").icon("settings"))
        .user_menu_item(
            MenuItem::new("Sign out", "/logout")
                .icon("logout")
                .method(Method::Post)
                .color(Color::Danger),
        )
}

/// The props shared with every page: what your Inertia middleware returns.
pub fn shared(user_count: usize) -> Value {
    json!({
        "panel": panel(user_count),
        "auth": { "user": { "id": 1, "name": "Admin User", "email": "admin@contoh.id" } },
        "errors": {},
    })
}

/// A query like the template sends after the user searches, filters and sorts.
pub fn sample_query_pairs() -> Vec<(&'static str, &'static str)> {
    vec![
        ("search", "a"),
        ("filters[role]", "Editor"),
        ("sort", "name"),
        ("direction", "asc"),
        ("page", "1"),
        ("perPage", "10"),
    ]
}
