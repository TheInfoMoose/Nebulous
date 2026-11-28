use std::path::Path;

use toml::{Table, Value};

use crate::error::{Result, TrackerError};

/// Top-level TOML key storing the manifest schema version.
pub const SCHEMA_KEY: &str = "schema_version";

/// Maximum `project.toml` schema version supported by this binary.
pub const MAX_PROJECT_SCHEMA_VERSION: u32 = 1;

/// Maximum `phase.toml` schema version supported by this binary.
pub const MAX_PHASE_SCHEMA_VERSION: u32 = 1;

/// Maximum `scope.toml` schema version supported by this binary.
pub const MAX_SCOPE_SCHEMA_VERSION: u32 = 1;

/// Reads `schema_version` from `raw`.
///
/// Returns `1` when the key is missing, not an integer, or less than `1`.
pub fn read_schema_version(raw: &Table) -> u32 {
    match raw.get(SCHEMA_KEY).and_then(Value::as_integer) {
        Some(v) if v >= 1 => u32::try_from(v).unwrap_or(u32::MAX),
        _ => 1,
    }
}

/// Checks that `raw`'s `schema_version` does not exceed `supported`.
///
/// Returns `Err(TrackerError::UnsupportedSchema)` when `found > supported`,
/// otherwise `Ok(found)`.
pub fn check_readable(raw: &Table, path: &Path, supported: u32) -> Result<u32> {
    let found = read_schema_version(raw);
    if found > supported {
        return Err(TrackerError::UnsupportedSchema {
            path: path.to_path_buf(),
            found,
            supported,
        });
    }
    Ok(found)
}

/// Recursively merges keys present in `old` but absent from `new` into `new`.
///
/// For each `(k, v)` in `old`:
/// - If `new` lacks `k`, a clone of `v` is inserted.
/// - If both values are TOML tables, `merge_unknown` recurses into them.
/// - Otherwise `new`'s value is kept.
///
/// Limitation: arrays are never merged element-wise (`new` always wins when an
/// array key exists in both `new` and `old`).
pub fn merge_unknown(new: &mut Table, old: &Table) {
    for (k, old_val) in old {
        match new.get_mut(k) {
            None => {
                new.insert(k.clone(), old_val.clone());
            }
            Some(Value::Table(new_sub)) => {
                if let Value::Table(old_sub) = old_val {
                    merge_unknown(new_sub, old_sub);
                }
            }
            Some(_) => {}
        }
    }
}

/// Extracts only the keys in `old` that are genuinely unknown to the model `roundtrip` represents.
///
/// `roundtrip` deserializes a raw table into the target model and serializes it back into a
/// `Table`, producing `known` (the exact keys the model understood and emitted).
/// Every key path present in `old` but absent from `known` is a candidate (recursing only
/// where the value is a table in both `old` and `known`).
///
/// For each candidate path, `unknown_keys` verifies two conditions:
/// 1. Removing the path from a clone of `old` still round-trips to `known` (proving it is not a
///    consumed non-default alias).
/// 2. Mutating the path's value in a clone of `old` to an incompatible probe type still succeeds
///    and round-trips to `known` (proving the model ignores the key rather than deserializing a
///    known `#[serde(default, skip_serializing_if = "...")]` field that held its default value).
///
/// Only candidates passing both checks are kept in the returned table.
///
/// Cost: one initial `roundtrip(old)` call plus up to two extra `roundtrip` calls per candidate
/// path (usually zero candidates).
pub fn unknown_keys<F>(old: &Table, roundtrip: F) -> Result<Table>
where
    F: Fn(&Table) -> Result<Table>,
{
    let known = roundtrip(old)?;
    let mut candidates = Vec::new();
    let mut prefix = Vec::new();
    collect_candidates(old, &known, &mut prefix, &mut candidates);

    let mut kept = Table::new();
    for (path, val) in candidates {
        let mut removed = old.clone();
        remove_path(&mut removed, &path);
        if !matches!(roundtrip(&removed), Ok(ref probed) if probed == &known) {
            continue;
        }

        let mut mutated = old.clone();
        set_path(&mut mutated, &path, incompatible_probe(val));
        if matches!(roundtrip(&mutated), Ok(ref probed) if probed == &known) {
            insert_path(&mut kept, &path, val.clone());
        }
    }
    Ok(kept)
}

fn incompatible_probe(val: &Value) -> Value {
    match val {
        Value::Table(_) => Value::Array(vec![Value::String(
            "__nebulous_unknown_key_probe__".to_string(),
        )]),
        _ => {
            let mut sentinel = Table::new();
            sentinel.insert(
                "__nebulous_unknown_key_probe__".to_string(),
                Value::Boolean(true),
            );
            Value::Table(sentinel)
        }
    }
}

fn set_path(table: &mut Table, path: &[&str], value: Value) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        table.insert((*first).to_string(), value);
    } else if let Some(Value::Table(sub)) = table.get_mut(*first) {
        set_path(sub, rest, value);
    }
}

fn collect_candidates<'a>(
    old: &'a Table,
    known: &Table,
    prefix: &mut Vec<&'a str>,
    out: &mut Vec<(Vec<&'a str>, &'a Value)>,
) {
    for (k, old_val) in old {
        prefix.push(k.as_str());
        match (old_val, known.get(k)) {
            (_, None) => {
                out.push((prefix.clone(), old_val));
            }
            (Value::Table(old_sub), Some(Value::Table(known_sub))) => {
                collect_candidates(old_sub, known_sub, prefix, out);
            }
            _ => {}
        }
        prefix.pop();
    }
}

fn remove_path(table: &mut Table, path: &[&str]) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        table.remove(*first);
    } else if let Some(Value::Table(sub)) = table.get_mut(*first) {
        remove_path(sub, rest);
    }
}

fn insert_path(table: &mut Table, path: &[&str], value: Value) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        table.insert((*first).to_string(), value);
    } else {
        let entry = table
            .entry((*first).to_string())
            .or_insert_with(|| Value::Table(Table::new()));
        if let Value::Table(sub) = entry {
            insert_path(sub, rest, value);
        }
    }
}

/// Stamps or removes `schema_version` on `table`.
///
/// Sets `schema_version = version` when `version > 1 || old_had_key`;
/// otherwise removes `schema_version` so v1 files without the key stay unchanged.
pub fn stamp(table: &mut Table, version: u32, old_had_key: bool) {
    if version > 1 || old_had_key {
        table.insert(SCHEMA_KEY.to_string(), Value::Integer(i64::from(version)));
    } else {
        table.remove(SCHEMA_KEY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};
    use std::path::PathBuf;

    #[derive(Serialize, Deserialize, Default)]
    struct Inner {
        x: u32,
    }

    #[derive(Serialize, Deserialize, Default)]
    struct S {
        a: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        b: Option<String>,
        #[serde(default, alias = "old_c")]
        c: Vec<u32>,
        #[serde(default)]
        n: Inner,
    }

    fn roundtrip_s(t: &Table) -> Result<Table> {
        let s = S::deserialize(Value::Table(t.clone()))?;
        Ok(Table::try_from(s)?)
    }

    fn parse_table(src: &str) -> Table {
        toml::from_str(src).expect("valid toml table")
    }

    #[test]
    fn unknown_keys_filters_known_aliases_and_keeps_unknowns() {
        let old = parse_table(
            r#"
            a = 1
            b = "x"
            zz = true
            "#,
        );
        assert_eq!(
            unknown_keys(&old, roundtrip_s).unwrap(),
            parse_table("zz = true")
        );

        let old_alias = parse_table(
            r#"
            a = 1
            old_c = [1]
            "#,
        );
        assert_eq!(unknown_keys(&old_alias, roundtrip_s).unwrap(), Table::new());

        let old_nested = parse_table(
            r#"
            a = 1
            [n]
            x = 1
            yy = 2
            "#,
        );
        assert_eq!(
            unknown_keys(&old_nested, roundtrip_s).unwrap(),
            parse_table("[n]\nyy = 2")
        );

        let old_clean = parse_table("a = 1");
        assert_eq!(unknown_keys(&old_clean, roundtrip_s).unwrap(), Table::new());
    }

    #[test]
    fn unknown_top_level_key_is_kept() {
        let old = parse_table(
            r#"
            title = "old"
            future_flag = true
            "#,
        );
        let mut new = parse_table(
            r#"
            title = "new"
            "#,
        );
        merge_unknown(&mut new, &old);
        assert_eq!(new.get("title").and_then(Value::as_str), Some("new"));
        assert_eq!(new.get("future_flag").and_then(Value::as_bool), Some(true));
    }

    #[test]
    fn unknown_key_inside_nested_table_is_kept() {
        let old = parse_table(
            r#"
            [item]
            id = "BUG-0001"
            future_field = "x"
            "#,
        );
        let mut new = parse_table(
            r#"
            [item]
            id = "BUG-0001"
            status = "closed"
            "#,
        );
        merge_unknown(&mut new, &old);
        let item = new
            .get("item")
            .and_then(Value::as_table)
            .expect("item table");
        assert_eq!(item.get("id").and_then(Value::as_str), Some("BUG-0001"));
        assert_eq!(item.get("status").and_then(Value::as_str), Some("closed"));
        assert_eq!(item.get("future_field").and_then(Value::as_str), Some("x"));
    }

    #[test]
    fn new_value_wins_on_conflict() {
        let old = parse_table(
            r#"
            status = "open"
            [nested]
            count = 1
            "#,
        );
        let mut new = parse_table(
            r#"
            status = "closed"
            [nested]
            count = 2
            "#,
        );
        merge_unknown(&mut new, &old);
        assert_eq!(new.get("status").and_then(Value::as_str), Some("closed"));
        let nested = new.get("nested").and_then(Value::as_table).unwrap();
        assert_eq!(nested.get("count").and_then(Value::as_integer), Some(2));
    }

    #[test]
    fn old_array_replaced_by_new_array() {
        let old = parse_table(
            r#"
            tags = ["a", "b", "c"]
            "#,
        );
        let mut new = parse_table(
            r#"
            tags = ["d"]
            "#,
        );
        merge_unknown(&mut new, &old);
        let tags = new.get("tags").and_then(Value::as_array).unwrap();
        assert_eq!(tags, &vec![Value::String("d".to_string())]);
    }

    #[test]
    fn check_readable_rejects_unsupported_schema() {
        let raw = parse_table("schema_version = 3");
        let path = PathBuf::from(".tracker/project.toml");
        let err = check_readable(&raw, &path, 2).expect_err("3 > 2 must error");
        match err {
            TrackerError::UnsupportedSchema {
                path: p,
                found,
                supported,
            } => {
                assert_eq!(p, path);
                assert_eq!(found, 3);
                assert_eq!(supported, 2);
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert_eq!(check_readable(&raw, &path, 3).unwrap(), 3);
    }

    #[test]
    fn missing_or_invalid_schema_key_reads_as_one() {
        let missing = parse_table("title = 'hello'");
        assert_eq!(read_schema_version(&missing), 1);

        let zero = parse_table("schema_version = 0");
        assert_eq!(read_schema_version(&zero), 1);

        let negative = parse_table("schema_version = -2");
        assert_eq!(read_schema_version(&negative), 1);

        let non_int = parse_table("schema_version = 'two'");
        assert_eq!(read_schema_version(&non_int), 1);
    }

    #[test]
    fn stamp_v1_without_old_key_leaves_no_key() {
        let mut table = parse_table("schema_version = 1\ntitle = 'a'");
        stamp(&mut table, 1, false);
        assert!(!table.contains_key(SCHEMA_KEY));

        stamp(&mut table, 1, true);
        assert_eq!(table.get(SCHEMA_KEY).and_then(Value::as_integer), Some(1));
    }

    #[test]
    fn stamp_v2_without_old_key_writes_two() {
        let mut table = parse_table("title = 'a'");
        stamp(&mut table, 2, false);
        assert_eq!(table.get(SCHEMA_KEY).and_then(Value::as_integer), Some(2));
    }

    #[test]
    fn unknown_keys_ignores_explicit_default_fields() {
        #[derive(Serialize, Deserialize, Default)]
        struct DefaultSkipped {
            title: String,
            #[serde(default, skip_serializing_if = "Option::is_none")]
            opt: Option<String>,
            #[serde(default, skip_serializing_if = "Vec::is_empty")]
            tags: Vec<String>,
            #[serde(default, skip_serializing_if = "String::is_empty")]
            note: String,
        }

        fn roundtrip_default_skipped(t: &Table) -> Result<Table> {
            let parsed = DefaultSkipped::deserialize(Value::Table(t.clone()))?;
            Ok(Table::try_from(parsed)?)
        }

        let old = parse_table(
            r#"
            title = "demo"
            tags = []
            note = ""
            future_flag = true
            "#,
        );
        assert_eq!(
            unknown_keys(&old, roundtrip_default_skipped).unwrap(),
            parse_table("future_flag = true")
        );

        let old_with_opt = parse_table(
            r#"
            title = "demo"
            opt = "present"
            tags = []
            note = ""
            future_flag = true
            "#,
        );
        assert_eq!(
            unknown_keys(&old_with_opt, roundtrip_default_skipped).unwrap(),
            parse_table("future_flag = true")
        );
    }
}
