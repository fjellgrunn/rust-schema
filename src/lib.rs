//! Native checks for the Fjell portability profile. Pass bounded parsed JSON.
use serde_json::{Map, Value as V, json};
use std::collections::HashSet;

pub type Result<T> = std::result::Result<T, Invalid>;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invalid {
    pub code: &'static str,
    pub path: &'static str,
}
impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} at {}", self.code, self.path)
    }
}
impl std::error::Error for Invalid {}
#[derive(Clone, Debug, PartialEq)]
pub struct Domain(V);
impl Domain {
    pub fn as_value(&self) -> &V {
        &self.0
    }
    pub fn kind(&self, k: &str) -> Result<&V> {
        self.0["items"].get(k).ok_or(KEY)
    }
}
const DOMAIN: Invalid = Invalid {
    code: "DOMAIN",
    path: "domain",
};
const KEY: Invalid = Invalid {
    code: "KEY",
    path: "key",
};
const ITEM: Invalid = Invalid {
    code: "ITEM",
    path: "item",
};
fn require(ok: bool, err: Invalid) -> Result<()> {
    if ok { Ok(()) } else { Err(err) }
}
fn exact(x: &V, keys: &[&str]) -> bool {
    x.as_object()
        .is_some_and(|o| o.len() == keys.len() && keys.iter().all(|k| o.contains_key(*k)))
}
fn name(x: &str) -> bool {
    (1..=64).contains(&x.len())
        && x.as_bytes()[0].is_ascii_alphabetic()
        && x.bytes().all(|b| b == b'_' || b.is_ascii_alphanumeric())
        && !matches!(
            x,
            "constructor"
                | "prototype"
                | "toString"
                | "toLocaleString"
                | "hasOwnProperty"
                | "valueOf"
                | "isPrototypeOf"
                | "propertyIsEnumerable"
        )
}
fn names(x: &V) -> Result<&[V]> {
    let xs = x.as_array().ok_or(DOMAIN)?;
    let mut seen = HashSet::new();
    for n in xs {
        let s = n.as_str().ok_or(DOMAIN)?;
        require(name(s) && seen.insert(s), DOMAIN)?;
    }
    Ok(xs)
}
const MAX: i64 = 9_007_199_254_740_991;
fn int(x: &V) -> Option<i64> {
    let n = x.as_f64()?;
    (n.fract() == 0.0 && n.abs() <= MAX as f64).then_some(n as i64)
}
// Applied after validation so fractions and out-of-range numbers never get rounded.
fn canonical(x: &V) -> V {
    match x {
        V::Array(a) => V::Array(a.iter().map(canonical).collect()),
        V::Object(m) => V::Object(m.iter().map(|(k, v)| (k.clone(), canonical(v))).collect()),
        V::Number(n) if n.is_f64() => int(x).map(V::from).unwrap_or_else(|| x.clone()),
        _ => x.clone(),
    }
}
fn integer(x: &V) -> Result<i64> {
    int(x).ok_or(DOMAIN)
}
fn id(x: &V) -> Result<V> {
    if let Some(n) = int(x) {
        return Ok(json!(n));
    }
    let s = x.as_str().ok_or(KEY)?;
    require(
        !s.is_empty() && !s.contains('\0') && s.chars().count() <= 256,
        KEY,
    )?;
    Ok(x.clone())
}
fn stamp(x: &V) -> bool {
    let Some(s) = x.as_str() else { return false };
    if s.len() != 24
        || !s.bytes().zip(b"0000-00-00T00:00:00.000Z").all(|(a, &b)| {
            if b == b'0' {
                a.is_ascii_digit()
            } else {
                a == b
            }
        })
    {
        return false;
    }
    let n = |a: usize, b: usize| s[a..b].parse::<u32>().unwrap_or(10000);
    let y = n(0, 4);
    let days = match n(5, 7) {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if y.is_multiple_of(400) || (y.is_multiple_of(4) && !y.is_multiple_of(100)) => 29,
        2 => 28,
        _ => 0,
    };
    y >= 1 && (1..=days).contains(&n(8, 10)) && n(11, 13) < 24 && n(14, 16) < 60 && n(17, 19) < 60
}
fn fields(v: &V) -> Result<&Map<String, V>> {
    v.as_object().ok_or(DOMAIN)
}
/// Validate owner suffixes, field constraints, views and reference targets.
pub fn domain(x: &V) -> Result<Domain> {
    require(
        exact(x, &["format", "name", "version", "items"])
            && x["format"] == "fjell.domain/1"
            && x["name"].as_str().is_some_and(name)
            && integer(&x["version"])? > 0,
        DOMAIN,
    )?;
    let items = fields(&x["items"])?;
    require(!items.is_empty(), DOMAIN)?;
    for (k, v) in items {
        require(
            name(k)
                && exact(v, &["id", "parents", "fields", "views", "refs"])
                && matches!(v["id"].as_str(), Some("string" | "integer")),
            DOMAIN,
        )?;
        let ps = names(&v["parents"])?;
        require(ps.len() <= 5, DOMAIN)?;
        for (i, p) in ps.iter().enumerate() {
            let ancestor = p.as_str().ok_or(DOMAIN)?;
            require(
                ancestor != k
                    && items
                        .get(ancestor)
                        .and_then(|a| a["parents"].as_array())
                        .is_some_and(|q| q.as_slice() == &ps[i + 1..]),
                DOMAIN,
            )?;
        }
        let fs = fields(&v["fields"])?;
        for (f, r) in fs {
            require(
                name(f)
                    && !matches!(f.as_str(), "events" | "key" | "refs" | "aggs")
                    && fields(r)?
                        .keys()
                        .all(|k| matches!(k.as_str(), "type" | "nullable" | "min" | "max"))
                    && matches!(r["type"].as_str(), Some("integer" | "string" | "boolean"))
                    && r.get("nullable").is_none_or(V::is_boolean),
                DOMAIN,
            )?;
            if r.get("min").is_some() || r.get("max").is_some() {
                require(
                    r["type"] == "integer"
                        && r.get("min").map(integer).transpose()?.unwrap_or(-MAX)
                            <= r.get("max").map(integer).transpose()?.unwrap_or(MAX),
                    DOMAIN,
                )?;
            }
        }
        for (r, t) in fields(&v["refs"])? {
            require(
                name(r) && t.as_str().is_some_and(|s| items.contains_key(s)),
                DOMAIN,
            )?;
        }
        for (w, cols) in fields(&v["views"])? {
            require(
                name(w)
                    && names(cols)?
                        .iter()
                        .all(|s| s.as_str().is_some_and(|n| fs.contains_key(n))),
                DOMAIN,
            )?;
        }
    }
    Ok(Domain(canonical(x)))
}
/// Collision-free compact key token, retaining types and the complete path.
pub fn identity(x: &V) -> Result<String> {
    require(
        (exact(x, &["kt", "pk"]) || exact(x, &["kt", "pk", "loc"]))
            && x["kt"].as_str().is_some_and(name),
        KEY,
    )?;
    let mut parts = vec![x["kt"].clone(), id(&x["pk"])?];
    if let Some(loc) = x.get("loc") {
        let loc = loc.as_array().ok_or(KEY)?;
        require((1..=5).contains(&loc.len()), KEY)?;
        for p in loc {
            require(
                exact(p, &["kt", "lk"]) && p["kt"].as_str().is_some_and(name),
                KEY,
            )?;
            parts.push(json!([p["kt"], id(&p["lk"])?]))
        }
    }
    Ok(V::Array(parts).to_string())
}
pub fn parent(x: &V) -> Result<Option<V>> {
    identity(x)?;
    let Some(path) = x["loc"].as_array() else {
        return Ok(None);
    };
    let mut p = json!({"kt":path[0]["kt"],"pk":path[0]["lk"]});
    if path.len() > 1 {
        p["loc"] = json!(&path[1..])
    }
    Ok(Some(canonical(&p)))
}
pub fn key(d: &Domain, x: &V) -> Result<V> {
    identity(x)?;
    let spec = d.kind(x["kt"].as_str().ok_or(KEY)?)?;
    let ps = spec["parents"].as_array().ok_or(DOMAIN)?;
    let loc = x["loc"].as_array().map(Vec::as_slice).unwrap_or_default();
    require(
        (spec["id"] == "integer") == int(&x["pk"]).is_some() && ps.len() == loc.len(),
        KEY,
    )?;
    for (p, l) in ps.iter().zip(loc) {
        require(
            p == &l["kt"]
                && (d.kind(p.as_str().ok_or(KEY)?)?["id"] == "integer") == int(&l["lk"]).is_some(),
            KEY,
        )?;
    }
    Ok(canonical(x))
}
fn scalar(f: &V, x: &V) -> bool {
    if x.is_null() {
        return f["nullable"] == true;
    }
    match f["type"].as_str() {
        Some("integer") => int(x).is_some_and(|n| {
            (int(&f["min"]).unwrap_or(-MAX)..=int(&f["max"]).unwrap_or(MAX)).contains(&n)
        }),
        Some("boolean") => x.is_boolean(),
        _ => x.as_str().is_some_and(|s| !s.contains('\0')),
    }
}
pub fn item(d: &Domain, x: &V) -> Result<V> {
    let k = key(d, &x["key"])?;
    let spec = d.kind(k["kt"].as_str().ok_or(KEY)?)?;
    let refs = fields(&spec["refs"])?;
    let fs = fields(&spec["fields"])?;
    require(
        x.as_object()
            .is_some_and(|o| o.len() == 2 + fs.len() + usize::from(!refs.is_empty()))
            && exact(&x["events"], &["created", "updated", "deleted"]),
        ITEM,
    )?;
    for tag in ["created", "updated", "deleted"] {
        let e = &x["events"][tag];
        require(
            exact(e, &["at"]) && ((tag == "deleted" && e["at"].is_null()) || stamp(&e["at"])),
            ITEM,
        )?;
    }
    for (f, rule) in fs {
        require(x.get(f).is_some_and(|val| scalar(rule, val)), ITEM)?;
    }
    if !refs.is_empty() {
        require(
            x["refs"].as_object().is_some_and(|o| o.len() == refs.len()),
            ITEM,
        )?;
        for (label, target) in refs {
            let r = &x["refs"][label];
            require(
                exact(r, &["key"]) && key(d, &r["key"])?["kt"] == *target,
                ITEM,
            )?;
        }
    }
    Ok(canonical(x))
}
/// Check a closed set. For one authorized row use [item].
pub fn snapshot(d: &Domain, raw: &V) -> Result<Vec<V>> {
    let mut tokens = HashSet::new();
    let mut rows = Vec::new();
    for r in raw.as_array().ok_or(ITEM)? {
        let row = item(d, r)?;
        require(
            tokens.insert(identity(&row["key"])?),
            Invalid {
                code: "DUPLICATE",
                path: "items",
            },
        )?;
        rows.push(row);
    }
    for row in &rows {
        if let Some(p) = parent(&row["key"])? {
            require(
                tokens.contains(&identity(&p)?),
                Invalid {
                    code: "MISSING",
                    path: "parent",
                },
            )?;
        }
        if let Some(refs) = row["refs"].as_object() {
            for r in refs.values() {
                require(
                    tokens.contains(&identity(&r["key"])?),
                    Invalid {
                        code: "MISSING",
                        path: "ref",
                    },
                )?;
            }
        }
    }
    Ok(rows)
}
pub fn project(d: &Domain, raw: &V, view: &str) -> Result<V> {
    let row = item(d, raw)?;
    let spec = d.kind(row["key"]["kt"].as_str().ok_or(KEY)?)?;
    let labels = spec["views"][view].as_array().ok_or(Invalid {
        code: "VIEW",
        path: "view",
    })?;
    let mut values = json!({});
    for f in labels {
        let k = f.as_str().ok_or(DOMAIN)?;
        values[k] = row[k].clone();
    }
    Ok(json!({"format":"fjell.view/1","view":view,"key":row["key"],"fields":values}))
}
/// The application authorizes the allow-list. This function performs no I/O.
pub fn patch(d: &Domain, raw: &V, changes: &V, writable: &[&str]) -> Result<V> {
    let mut row = item(d, raw)?;
    let spec = d.kind(row["key"]["kt"].as_str().ok_or(KEY)?)?;
    const PATCH: Invalid = Invalid {
        code: "PATCH",
        path: "fields",
    };
    let changes = changes.as_object().ok_or(PATCH)?;
    require(!changes.is_empty(), PATCH)?;
    for (k, v) in changes {
        require(
            writable.contains(&k.as_str()) && spec["fields"].get(k).is_some(),
            PATCH,
        )?;
        row[k] = v.clone()
    }
    item(d, &row)
}
