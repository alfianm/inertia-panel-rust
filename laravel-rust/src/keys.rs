//! Record keys from requests: a segment of the URL, the `ids` of an action, `?ids[]=1&ids[]=2`. Any key
//! type laravel-rust supports parses from text: integers, `Uuid`, `Ulid`, `String`.

use std::str::FromStr;

use serde_json::Value;

/// The keys of an action's `ids`: numbers or text, each parsed as `K`. `None` when any can't be,
/// such as a number for a UUID key, or `null`.
pub(crate) fn keys<K: FromStr>(ids: &[Value]) -> Option<Vec<K>> {
    ids.iter()
        .map(|id| match id {
            Value::String(text) => parse_key(text),
            Value::Number(number) => parse_key(&number.to_string()),
            _ => None,
        })
        .collect()
}

/// A key from text, such as a segment of the URL.
pub(crate) fn parse_key<K: FromStr>(text: &str) -> Option<K> {
    text.parse().ok()
}

/// The keys of a download's `ids[]`, each read whole as a `K`; `None` when any isn't one.
pub(crate) fn parse_keys<K: FromStr>(texts: &[String]) -> Option<Vec<K>> {
    texts.iter().map(|text| parse_key(text)).collect()
}

#[cfg(test)]
mod tests {
    use super::{keys, parse_key, parse_keys};
    use laravel::str::Uuid;
    use serde_json::json;

    const A: &str = "0193b6d2-7c1a-7000-8000-000000000001";
    const B: &str = "0193b6d2-7c1a-7000-8000-000000000002";

    fn uuid(text: &str) -> Uuid {
        text.parse().unwrap()
    }

    #[test]
    fn integer_keys_come_as_numbers_or_text() {
        assert_eq!(keys::<i64>(&[json!(1), json!("2")]), Some(vec![1, 2]));
        assert_eq!(keys::<i64>(&[json!("x")]), None);
        assert_eq!(keys::<i64>(&[json!(null)]), None);
        assert_eq!(keys::<i64>(&[json!(1.5)]), None);
    }

    #[test]
    fn uuid_keys_come_as_text() {
        assert_eq!(keys::<Uuid>(&[json!(A)]), Some(vec![uuid(A)]));
        assert_eq!(keys::<Uuid>(&[json!(1)]), None);
        assert_eq!(keys::<Uuid>(&[json!("bukan")]), None);
    }

    #[test]
    fn a_key_in_the_url_parses_in_any_form_its_type_reads() {
        assert_eq!(
            parse_key::<Uuid>("0193B6D27C1A70008000000000000001"),
            Some(uuid(A))
        );
        assert_eq!(parse_key::<Uuid>("bukan-uuid"), None);
        assert_eq!(parse_key::<i64>("12"), Some(12));
        assert_eq!(parse_key::<i64>("12abc"), None);
    }

    #[test]
    fn download_ids_are_read_whole() {
        let texts = |list: &[&str]| list.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
        assert_eq!(parse_keys::<i64>(&texts(&["1", "2"])), Some(vec![1, 2]));
        assert_eq!(parse_keys::<i64>(&texts(&["1", "x"])), None);
        assert_eq!(parse_keys::<i64>(&[]), Some(vec![]));
        assert_eq!(
            parse_keys::<Uuid>(&texts(&[A, B])),
            Some(vec![uuid(A), uuid(B)])
        );
        // A text key keeps its comma and its spaces.
        assert_eq!(
            parse_keys::<String>(&texts(&["A,B", " x"])),
            Some(vec!["A,B".to_owned(), " x".to_owned()])
        );
    }

    #[test]
    fn texts() {
        assert_eq!(
            crate::Texts::indonesian("Kupon").invalid_ids,
            "Pilihan data tidak dikenali."
        );
        assert_eq!(
            crate::Texts::english("Coupon").invalid_ids,
            "The selection couldn't be read."
        );
    }
}
