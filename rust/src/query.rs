use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Asc,
    Desc,
}

/// Search, sort, filters and pagination of a table.
///
/// The template sends them as query string parameters:
/// `?search=&sort=&direction=&page=&perPage=&filters[role]=`.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Query {
    pub search: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    pub direction: Direction,
    pub filters: BTreeMap<String, String>,
    pub page: u32,
    pub per_page: u32,
}

impl Default for Query {
    fn default() -> Self {
        Self {
            search: String::new(),
            sort: None,
            direction: Direction::Asc,
            filters: BTreeMap::new(),
            page: 1,
            per_page: 10,
        }
    }
}

impl Query {
    pub fn new() -> Self {
        Self::default()
    }

    /// Default sort, used when the request does not ask for one.
    pub fn sort(mut self, column: impl Into<String>, direction: Direction) -> Self {
        self.sort = Some(column.into());
        self.direction = direction;
        self
    }

    pub fn per_page(mut self, n: u32) -> Self {
        self.per_page = n.max(1);
        self
    }

    /// Read the query string pairs on top of `defaults`. Pass already-decoded pairs,
    /// for example from your framework's query map.
    pub fn from_pairs<I, K, V>(pairs: I, defaults: Query) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut q = defaults;
        for (k, v) in pairs {
            let (k, v) = (k.as_ref(), v.as_ref().trim());
            match k {
                "search" => q.search = v.to_string(),
                "sort" if !v.is_empty() => q.sort = Some(v.to_string()),
                "direction" => {
                    q.direction = if v.eq_ignore_ascii_case("desc") {
                        Direction::Desc
                    } else {
                        Direction::Asc
                    }
                }
                "page" => q.page = v.parse().unwrap_or(1).max(1),
                "perPage" => q.per_page = v.parse().unwrap_or(q.per_page).max(1),
                _ => {
                    if let Some(name) = k.strip_prefix("filters[").and_then(|r| r.strip_suffix(']'))
                    {
                        if v.is_empty() {
                            q.filters.remove(name);
                        } else {
                            q.filters.insert(name.to_string(), v.to_string());
                        }
                    }
                }
            }
        }
        q
    }

    /// Keep the sort only if it is one of `allowed`; otherwise use `fallback`.
    /// Always do this before putting the sort column into SQL.
    /// Reads the query string of a full URL, such as Laravel Rust's `request.full_url()`.
    /// A bare query string (`search=a&page=2`) works too. Keys and values are percent-decoded,
    /// so `filters%5Brole%5D=Editor` and `filters[role]=Editor` mean the same.
    pub fn from_url(url: &str, defaults: Query) -> Self {
        let without_fragment = url.split('#').next().unwrap_or("");
        let qs = match without_fragment.split_once('?') {
            Some((_, qs)) => qs,
            None if without_fragment.contains('=') && !without_fragment.contains('/') => {
                without_fragment
            }
            None => "",
        };
        let pairs = qs.split('&').filter(|p| !p.is_empty()).map(|pair| {
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            (percent_decode(k), percent_decode(v))
        });
        Self::from_pairs(pairs, defaults)
    }

    pub fn allow_sort(mut self, allowed: &[&str], fallback: (&str, Direction)) -> Self {
        let ok = self
            .sort
            .as_deref()
            .map(|s| allowed.contains(&s))
            .unwrap_or(false);
        if !ok {
            self.sort = Some(fallback.0.to_string());
            self.direction = fallback.1;
        }
        self
    }

    /// Keep `per_page` only if it is one of `allowed`; otherwise use the first.
    pub fn allow_per_page(mut self, allowed: &[u32]) -> Self {
        if !allowed.contains(&self.per_page) {
            if let Some(first) = allowed.first() {
                self.per_page = *first;
            }
        }
        self
    }

    /// Keep only filters named in `allowed`.
    pub fn allow_filters(mut self, allowed: &[&str]) -> Self {
        self.filters.retain(|k, _| allowed.contains(&k.as_str()));
        self
    }

    pub fn filter(&self, name: &str) -> Option<&str> {
        self.filters.get(name).map(String::as_str)
    }

    pub fn is_desc(&self) -> bool {
        self.direction == Direction::Desc
    }
}

/// `application/x-www-form-urlencoded` decoding: `+` is a space, `%XX` is a byte.
/// Malformed escapes are kept as they are; invalid UTF-8 is replaced.
fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match hex {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                        continue;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
