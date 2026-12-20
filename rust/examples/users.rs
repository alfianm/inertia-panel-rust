//! Prints the Users pages as Inertia page objects, or writes them as the shared fixtures.
//!
//!     cargo run --example users                         # print all pages
//!     cargo run --example users -- --write ../contract/fixtures

#[path = "../tests/common/users.rs"]
mod users;

use inertia_panel::Query;
use serde_json::{json, Value};

fn fixtures() -> Vec<(&'static str, Value)> {
    let all = users::demo_users();
    let index = users::index_page(&all, users::default_query());
    let filtered = users::index_page(
        &all,
        Query::from_pairs(users::sample_query_pairs(), users::default_query()),
    );
    let create = users::create_page();
    let edit = users::edit_page(&all[0]);
    let view = users::view_page(&all[0]);
    let suspended = users::view_page(&all[3]);
    let login = users::login_page();
    let dashboard = users::dashboard_page(&all);
    vec![
        ("shared", users::shared(all.len())),
        (
            "users-index",
            json!({ "component": index.component(), "url": "/admin/users", "props": index }),
        ),
        (
            "users-index-query",
            json!({ "component": filtered.component(), "url": "/admin/users?search=a&filters[role]=Editor&sort=name&direction=asc&perPage=10", "props": filtered }),
        ),
        (
            "users-create",
            json!({ "component": create.component(), "url": "/admin/users/create", "props": create }),
        ),
        (
            "users-edit",
            json!({ "component": edit.component(), "url": "/admin/users/1/edit", "props": edit }),
        ),
        (
            "users-view",
            json!({ "component": view.component(), "url": "/admin/users/1", "props": view }),
        ),
        (
            "login",
            json!({ "component": login.component(), "url": "/admin/login", "props": login }),
        ),
        (
            "dashboard",
            json!({ "component": dashboard.component(), "url": "/admin", "props": dashboard }),
        ),
        (
            "users-view-suspended",
            json!({ "component": suspended.component(), "url": "/admin/users/4", "props": suspended }),
        ),
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let write_dir = args
        .iter()
        .position(|a| a == "--write")
        .and_then(|i| args.get(i + 1))
        .cloned();
    for (name, value) in fixtures() {
        let text = serde_json::to_string_pretty(&value).expect("serialize") + "\n";
        match &write_dir {
            Some(dir) => {
                let path = format!("{dir}/{name}.json");
                std::fs::write(&path, text).expect("write fixture");
                println!("wrote {path}");
            }
            None => println!("// {name}\n{text}"),
        }
    }
}
