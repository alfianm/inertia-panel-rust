//! "Needs a look": counting the records under each filter option a resource marks with
//! [`Filter::attention`](inertia_panel::Filter::attention), for its list and for the dashboard.

use inertia_panel::{AttentionEntry, AttentionItem, Color, Filter, IndexPage, Table};
use laravel::http::Request;

use crate::panel::BoxFuture;
use crate::resource::{PanelResource, url};

/// A marked option: filter name, option value, option label and color.
pub(crate) type Wanted = (String, String, String, Color);

/// The marked options of `filters`, in the order of their options. A mark whose value isn't one
/// of the options is left out.
pub(crate) fn wanted(filters: &[Filter]) -> Vec<Wanted> {
    filters
        .iter()
        .flat_map(|filter| {
            filter.options.iter().filter_map(move |option| {
                let color = *filter.attention.get(&option.value)?;
                Some((
                    filter.name.clone(),
                    option.value.clone(),
                    option.label.clone(),
                    color,
                ))
            })
        })
        .collect()
}

/// The list at `base` with one filter applied, such as `/admin/products?filters[stok]=habis`.
pub(crate) fn filtered_url(base: &str, filter: &str, value: &str) -> String {
    format!(
        "{base}?filters[{}]={}",
        inertia_panel::encode_uri_component(filter),
        inertia_panel::encode_uri_component(value)
    )
}

/// Whether a request for a list wants the counts of its attention chips. The list's search,
/// sort, filter and page links reload it partially without `table.attention`: the counts are over
/// all records, so the browser keeps the ones it has.
pub(crate) fn counts_wanted(request: &Request) -> bool {
    counts_wanted_by(
        request.header("X-Inertia-Partial-Component"),
        request.header("X-Inertia-Partial-Data"),
        request.header("X-Inertia-Partial-Except"),
    )
}

/// [`counts_wanted`] from the partial reload's headers: its component, and the comma-separated
/// prop paths it asks for (`only`) or leaves out (`except`).
fn counts_wanted_by(component: Option<&str>, only: Option<&str>, except: Option<&str>) -> bool {
    const ATTENTION: &str = "table.attention";
    if component != Some(IndexPage::COMPONENT) {
        return true;
    }
    if paths(except).any(|path| within(ATTENTION, path)) {
        return false;
    }
    only.is_none() || paths(only).any(|path| within(ATTENTION, path) || within(path, ATTENTION))
}

/// The prop paths of a partial reload header.
fn paths(list: Option<&str>) -> impl Iterator<Item = &str> {
    list.into_iter()
        .flat_map(|list| list.split(','))
        .map(str::trim)
        .filter(|path| !path.is_empty())
}

/// Whether the prop `path` is `ancestor` or inside it, as Inertia matches partial reloads.
fn within(path: &str, ancestor: &str) -> bool {
    path.strip_prefix(ancestor)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
}

/// How many of all the resource's records each marked option of `table` matches, through
/// [`PanelResource::filter`]. The search and filters the user chose don't change these counts.
/// Options no record matches are left out. One `COUNT` query per marked option.
pub(crate) async fn table_attention<R: PanelResource>(
    table: &Table,
) -> laravel::Result<Vec<AttentionItem>> {
    let mut items = Vec::new();
    for (filter, value, label, color) in wanted(&table.filters) {
        let count = R::filter(R::query(), &filter, &value).count().await?;
        if count > 0 {
            items.push(AttentionItem::new(filter, value, label, count, color));
        }
    }
    Ok(items)
}

/// The resource's lines on the dashboard's attention card, or `None` when its table marks no
/// filter option.
pub(crate) fn entries<R: PanelResource>()
-> BoxFuture<'static, laravel::Result<Option<Vec<AttentionEntry>>>> {
    Box::pin(async {
        let table = R::table().await?;
        if wanted(&table.filters).is_empty() {
            return Ok(None);
        }
        let items = table_attention::<R>(&table).await?;
        let list = url::<R>()?;
        Ok(Some(
            items
                .into_iter()
                .map(|item| AttentionEntry {
                    resource: R::PLURAL_LABEL.to_owned(),
                    url: filtered_url(&list, &item.filter, &item.value),
                    item,
                })
                .collect(),
        ))
    })
}

#[cfg(test)]
mod tests {
    use inertia_panel::{AttentionWidget, DashboardWidget};

    use super::*;

    fn stock() -> Filter {
        Filter::select("stok").options([
            ("tersedia", "Tersedia"),
            ("menipis", "Stok 5 atau kurang"),
            ("habis", "Habis"),
        ])
    }

    fn owned(
        filter: &str,
        value: &str,
        label: &str,
        color: Color,
    ) -> (String, String, String, Color) {
        (filter.into(), value.into(), label.into(), color)
    }

    #[test]
    fn wanted_keeps_marked_options_in_option_order() {
        let filter = stock()
            .attention("habis", Color::Danger)
            .attention("menipis", Color::Warning);
        assert_eq!(
            wanted(&[filter]),
            vec![
                owned("stok", "menipis", "Stok 5 atau kurang", Color::Warning),
                owned("stok", "habis", "Habis", Color::Danger),
            ]
        );
    }

    #[test]
    fn wanted_ignores_a_mark_without_its_option() {
        assert!(wanted(&[stock().attention("hilang", Color::Danger)]).is_empty());
    }

    mod hidden {
        use inertia_panel::{Form, Infolist, Operation, Table};
        use laravel::auth::{Access, Authenticatable};
        use laravel::db::Builder;
        use laravel::hash::PasswordHash;
        use laravel::model::model;

        use crate::{Panel, PanelResource, Resources};

        thread_local! {
            /// How often `Members::can_view_any` was asked, on this test's thread.
            pub static ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        }

        #[model]
        pub struct Member {
            pub id: i64,
            pub email: String,
        }

        impl Authenticatable for Member {
            type Id = i64;
            fn auth_id(&self) -> i64 {
                self.id
            }
            fn auth_password(&self) -> Option<&PasswordHash> {
                None
            }
            fn remember_token(&self) -> Option<&str> {
                None
            }
        }

        #[laravel::input]
        #[validate(authenticated)]
        pub struct Nothing {}

        pub struct Back;

        impl Panel for Back {
            type User = Member;
            const PATH: &'static str = "/back";

            async fn can_access(_: &Member) -> laravel::Result<Access> {
                Ok(Access::allow())
            }

            fn resources(resources: &mut Resources<Self>) {
                resources.add::<Members>();
            }

            async fn widgets(_: &Member) -> laravel::Result<Vec<inertia_panel::DashboardWidget>> {
                Ok(vec![
                    inertia_panel::DashboardWidget::attention("Needs a look"),
                    inertia_panel::Widget::stat("Members", 3).into(),
                ])
            }
        }

        /// A list no one may open, with an option marked for attention.
        pub struct Members;

        impl PanelResource for Members {
            type Panel = Back;
            type Model = Member;
            type Store = Nothing;
            type Update = Nothing;
            const SLUG: &'static str = "members";
            const LABEL: &'static str = "Member";
            const PLURAL_LABEL: &'static str = "Members";

            fn query() -> Builder<Member> {
                Member::query()
            }
            async fn table() -> laravel::Result<Table> {
                Ok(Table::new()
                    .filter(super::stock().attention("habis", inertia_panel::Color::Danger)))
            }
            async fn form(_: Operation) -> laravel::Result<Form> {
                Ok(Form::new())
            }
            fn infolist() -> Infolist {
                Infolist::new()
            }
            fn title(member: &Member) -> String {
                member.email.clone()
            }
            async fn create(_: &Member, _: Nothing) -> laravel::Result<Member> {
                unreachable!()
            }
            async fn update(_: &Member, member: Member, _: Nothing) -> laravel::Result<Member> {
                Ok(member)
            }
            async fn can_view_any(_: &Member) -> laravel::Result<Access> {
                ASKED.with(|asked| asked.set(asked.get() + 1));
                Ok(Access::deny("No."))
            }
        }
    }

    fn member() -> hidden::Member {
        hidden::Member {
            id: 1,
            email: "a@b.c".into(),
            __connection: Default::default(),
        }
    }

    /// The dashboard of the test panel, built inside an application that has its routes. Its
    /// one list is denied before any query is made, so no database is needed.
    async fn dashboard() -> Vec<DashboardWidget> {
        let app = laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(crate::PanelProvider::<hidden::Back>::new());
            })
            .create();
        let member = member();
        app.scope(async || crate::layout::dashboard_content::<hidden::Back>(&member, "/back").await)
            .await
            .unwrap()
            .0
    }

    #[tokio::test]
    async fn the_dashboard_asks_each_list_once() {
        dashboard().await;
        assert_eq!(hidden::ASKED.with(std::cell::Cell::get), 1);
    }

    #[tokio::test]
    async fn the_dashboard_drops_attention_when_no_list_it_may_open_marks_an_option() {
        let widgets = dashboard().await;
        assert_eq!(widgets.len(), 1);
        assert!(matches!(widgets[0], DashboardWidget::Stat(_)));
    }

    fn entry(count: u64) -> AttentionEntry {
        AttentionEntry {
            resource: "Products".into(),
            url: "/admin/products?filters[stok]=habis".into(),
            item: AttentionItem::new("stok", "habis", "Habis", count, Color::Danger),
        }
    }

    #[test]
    fn attention_items_the_app_set_itself_are_kept() {
        let own = DashboardWidget::from(AttentionWidget::new("Mine").items([entry(9)]));
        let mut widgets = vec![own.clone(), DashboardWidget::attention("Counted")];
        crate::layout::fill_attention(&mut widgets, Some(&[entry(2)]));
        assert_eq!(widgets[0], own);
        assert_eq!(
            widgets[1],
            DashboardWidget::from(AttentionWidget::new("Counted").items([entry(2)]))
        );
    }

    #[test]
    fn with_nothing_to_count_only_attention_widgets_the_app_filled_stay() {
        let own = DashboardWidget::from(AttentionWidget::new("Mine").items([entry(9)]));
        let mut widgets = vec![DashboardWidget::attention("Counted"), own.clone()];
        crate::layout::fill_attention(&mut widgets, None);
        assert_eq!(widgets, vec![own]);
    }

    #[test]
    fn a_partial_reload_without_the_attention_skips_the_counts() {
        let list = Some(inertia_panel::IndexPage::COMPONENT);
        assert!(counts_wanted_by(None, None, None));
        assert!(counts_wanted_by(list, None, Some("records")));
        assert!(counts_wanted_by(list, Some("table,records"), None));
        assert!(counts_wanted_by(
            Some("other/page"),
            None,
            Some("table.attention")
        ));
        assert!(!counts_wanted_by(list, None, Some("table.attention")));
        assert!(!counts_wanted_by(list, None, Some("records, table")));
        assert!(!counts_wanted_by(list, Some("records"), None));
    }

    #[test]
    fn filtered_url_encodes_the_value() {
        assert_eq!(
            filtered_url("/admin/products", "stok", "a b&c"),
            "/admin/products?filters[stok]=a%20b%26c"
        );
    }
}
