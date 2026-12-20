//! The crate must produce exactly the JSON in `contract/fixtures`. The Go module is tested
//! against the same files, so both backends stay interchangeable for the React pages.

mod common;

use common::users;
use inertia_panel::{Direction, PageInfo, Query};
use serde_json::{json, Value};

fn fixture(name: &str) -> Value {
    let path = format!(
        "{}/../contract/fixtures/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path}: {e}"));
    serde_json::from_str(&text).expect("fixture is JSON")
}

fn props(name: &str) -> Value {
    fixture(name)["props"].clone()
}

#[test]
fn index_matches_fixture() {
    let all = users::demo_users();
    let page = users::index_page(&all, users::default_query());
    assert_eq!(page.component(), "admin/resources/index");
    assert_eq!(serde_json::to_value(&page).unwrap(), props("users-index"));
}

#[test]
fn query_from_pairs_matches_fixture() {
    let all = users::demo_users();
    let q = Query::from_pairs(users::sample_query_pairs(), users::default_query());
    assert_eq!(q.sort.as_deref(), Some("name"));
    assert_eq!(q.direction, Direction::Asc);
    assert_eq!(q.filter("role"), Some("Editor"));
    let page = users::index_page(&all, q);
    assert_eq!(
        serde_json::to_value(&page).unwrap(),
        props("users-index-query")
    );
}

#[test]
fn form_pages_match_fixtures() {
    let all = users::demo_users();
    let create = users::create_page();
    let edit = users::edit_page(&all[0]);
    assert_eq!(create.component(), "admin/resources/create");
    assert_eq!(edit.component(), "admin/resources/edit");
    assert_eq!(
        serde_json::to_value(&create).unwrap(),
        props("users-create")
    );
    assert_eq!(serde_json::to_value(&edit).unwrap(), props("users-edit"));
}

#[test]
fn view_pages_match_fixtures() {
    let all = users::demo_users();
    assert_eq!(
        serde_json::to_value(users::view_page(&all[0])).unwrap(),
        props("users-view")
    );
    assert_eq!(
        serde_json::to_value(users::view_page(&all[3])).unwrap(),
        props("users-view-suspended")
    );
}

#[test]
fn login_page_matches_fixture() {
    let login = users::login_page();
    assert_eq!(login.component(), "admin/auth/login");
    assert_eq!(serde_json::to_value(&login).unwrap(), props("login"));
}

#[test]
fn dashboard_page_matches_fixture() {
    let dashboard = users::dashboard_page(&users::demo_users());
    assert_eq!(dashboard.component(), "admin/dashboard");
    assert_eq!(
        serde_json::to_value(&dashboard).unwrap(),
        props("dashboard")
    );
}

#[test]
fn shared_props_match_fixture() {
    assert_eq!(users::shared(10), fixture("shared"));
}

#[test]
fn page_info_clamps_and_counts() {
    assert_eq!(
        PageInfo::new(0, 3, 10),
        PageInfo {
            total: 0,
            from: 0,
            to: 0,
            page: 1,
            last_page: 1,
            per_page: 10
        }
    );
    assert_eq!(
        PageInfo::new(23, 3, 10),
        PageInfo {
            total: 23,
            from: 21,
            to: 23,
            page: 3,
            last_page: 3,
            per_page: 10
        }
    );
    assert_eq!(PageInfo::new(23, 9, 10).page, 3);
}

#[test]
fn query_rejects_unknown_sort_and_filters() {
    let q = Query::from_pairs(
        [
            ("sort", "password"),
            ("filters[secret]", "x"),
            ("perPage", "1000"),
        ],
        Query::new(),
    )
    .allow_sort(&["name"], ("name", Direction::Asc))
    .allow_filters(&["role"])
    .allow_per_page(&[10, 25]);
    assert_eq!(q.sort.as_deref(), Some("name"));
    assert!(q.filters.is_empty());
    assert_eq!(q.per_page, 10);
    assert_eq!(
        serde_json::to_value(&q).unwrap(),
        json!({ "search": "", "sort": "name", "direction": "asc", "filters": {}, "page": 1, "perPage": 10 })
    );
}

#[test]
fn query_from_url_matches_query_from_pairs() {
    let url = "https://example.com/admin/users?search=a&filters%5Brole%5D=Editor&sort=name&direction=asc&page=1&perPage=10#top";
    let from_url = Query::from_url(url, users::default_query());
    let from_pairs = Query::from_pairs(users::sample_query_pairs(), users::default_query());
    assert_eq!(from_url, from_pairs);

    let q = Query::from_url(
        "search=budi+santoso&filters[status]=Active&bad=%zz",
        users::default_query(),
    );
    assert_eq!(q.search, "budi santoso");
    assert_eq!(q.filter("status"), Some("Active"));

    assert_eq!(
        Query::from_url("https://example.com/admin/users", users::default_query()),
        users::default_query()
    );
}
