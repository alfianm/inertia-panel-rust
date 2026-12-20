//! Options of searchable selects, asked for as the user types.

use std::str::FromStr;

use crate::keys::parse_key;
use inertia_panel::SelectOption;
use laravel::db::{Builder, col};
use laravel::model::Model;

use crate::resource::{PanelResource, qualified};

/// How many options a search answers with at most.
pub const OPTIONS_LIMIT: u64 = 50;

/// What a searchable select asks [`PanelResource::options`] for: the options matching what the
/// user typed, or the option of a value the form already holds.
#[laravel::query]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionSearch {
    /// The field of the form, such as `category_id`.
    pub field: String,
    /// What the user typed. Empty when the list has just opened.
    #[default]
    pub search: String,
    /// The current value, whose label the form needs, such as when editing a record.
    pub value: Option<String>,
}

impl OptionSearch {
    /// The options among the records of `query`, labelled by their `label` column: the record
    /// whose key is the current value, or else the first [`OPTIONS_LIMIT`] whose label contains
    /// the search, by label. `option` turns a record into its option.
    ///
    /// ```ignore
    /// async fn options(field: &str, search: &OptionSearch) -> laravel::Result<Vec<SelectOption>> {
    ///     match field {
    ///         "category_id" => {
    ///             search
    ///                 .models(Category::query(), "name", |c| SelectOption::new(c.id.to_string(), &c.name))
    ///                 .await
    ///         }
    ///         _ => Ok(Vec::new()),
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn models<M: Model<Key: FromStr>>(
        &self,
        query: Builder<M>,
        label: &str,
        option: impl Fn(&M) -> SelectOption,
    ) -> laravel::Result<Vec<SelectOption>> {
        let query = match &self.value {
            Some(value) => {
                let Some(key) = parse_key::<M::Key>(value.trim()) else {
                    return Ok(Vec::new());
                };
                query.filter(M::META.key.eq(key))
            }
            None => {
                let search = self.search.trim();
                let query = if search.is_empty() {
                    query
                } else {
                    query.filter(col(qualified::<M>(label)).contains(search))
                };
                query
                    .order_by(col(qualified::<M>(label)))
                    .limit(OPTIONS_LIMIT)
            }
        };

        Ok(query.get().await?.iter().map(option).collect())
    }
}

/// The URL a searchable select of `R`'s form asks for its options, answered by
/// [`PanelResource::options`]: `Field::select("category_id").options_url(options_url::<Self>("category_id")?)`.
///
/// # Errors
///
/// Fails when the resource's routes aren't registered.
pub fn options_url<R: PanelResource>(field: &str) -> laravel::Result<String> {
    let base = crate::resource::url::<R>()?;
    Ok(format!(
        "{base}/options/search?field={}",
        inertia_panel::encode_uri_component(field)
    ))
}

#[cfg(test)]
mod tests {
    use inertia_panel::encode_uri_component as encode;

    #[test]
    fn field_names_are_encoded() {
        assert_eq!(encode("category_id"), "category_id");
        assert_eq!(encode("tags[0] & co"), "tags%5B0%5D%20%26%20co");
    }
}
