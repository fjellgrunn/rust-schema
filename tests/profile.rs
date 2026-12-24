use fjell_schema::{domain, identity, item, key, parent, patch, project, snapshot};
use serde_json::{Value as V, json};
fn read(n: &str) -> V {
    serde_json::from_str(&std::fs::read_to_string(format!("fixtures/{n}.json")).unwrap()).unwrap()
}
#[test]
fn vectors() {
    for case in read("cases").as_array().unwrap() {
        let n = case["fixture"].as_str().unwrap();
        let mut d = read(n);
        let mut rows = read(&format!("{n}-items"));
        let path = case["path"].as_array().unwrap();
        let schema = case["op"] == "domain";
        if !path.is_empty() {
            let mut x = if schema { &mut d } else { &mut rows };
            for k in path {
                x = if let Some(i) = k.as_u64() {
                    &mut x[i as usize]
                } else {
                    &mut x[k.as_str().unwrap()]
                };
            }
            *x = case["value"].clone();
        }
        let ok = domain(&d)
            .is_ok_and(|def| schema || snapshot(&def, &rows).is_ok_and(|rs| json!(rs) == rows));
        assert_eq!(case["valid"], ok, "{}", case["name"]);
    }
}
#[test]
fn nested_zero() {
    let d = domain(&read("ledger")).unwrap();
    let rows = read("ledger-items");
    let k = &rows[2]["key"];
    assert_eq!(
        identity(k).unwrap(),
        r#"["entry",0,["statement","2026-11"],["account","acct-7"]]"#
    );
    assert_eq!(parent(k).unwrap(), Some(rows[1]["key"].clone()));
    assert!(parent(&rows[0]["key"]).unwrap().is_none());
    let mut mixed = k.clone();
    mixed["pk"] = json!("0");
    assert_ne!(identity(k).unwrap(), identity(&mixed).unwrap());
    assert!(key(&d, &mixed).is_err());
    assert_eq!(
        identity(&json!({"kt":"x","pk":"🏟"})).unwrap(),
        r#"["x","🏟"]"#
    );
    assert_eq!(
        identity(&json!({"kt":"x","pk":-0.0})).unwrap(),
        r#"["x",0]"#
    );
}
#[test]
fn projection_and_authorized_patch() {
    let d = domain(&read("ledger")).unwrap();
    let row = &read("ledger-items")[2];
    let view = project(&d, row, "summary").unwrap();
    assert_eq!(
        view["fields"],
        json!({"amountMinor":-1250,"currency":"USD"})
    );
    assert!(item(&d, &view).is_err());
    assert!(project(&d, row, "internal").is_err());
    let changed = patch(&d, row, &json!({"amountMinor":0}), &["amountMinor"]).unwrap();
    assert_eq!(row["amountMinor"], -1250);
    assert_eq!(changed["amountMinor"], 0);
    assert_eq!(changed["category"], "books");
    for diff in [
        json!({}),
        json!({"category":"x"}),
        json!({"key":row["key"]}),
        json!({"amountMinor":true}),
    ] {
        assert!(patch(&d, row, &diff, &["amountMinor", "key"]).is_err());
    }
}
#[test]
fn leap_and_optional() {
    let mut def = read("ledger");
    def["items"]["account"]["fields"]["label"] = json!({"type":"boolean","nullable":true});
    let d = domain(&def).unwrap();
    let mut row = read("ledger-items")[0].clone();
    row["label"] = V::Null;
    row["events"]["deleted"]["at"] = json!("2024-02-29T23:59:59.123Z");
    assert!(item(&d, &row).is_ok());
    row["events"]["deleted"]["at"] = json!("1900-02-29T23:59:59.123Z");
    assert!(item(&d, &row).is_err());
}

#[test]
fn integral_values_have_one_representation() {
    let d = domain(&read("ledger")).unwrap();
    let mut row = read("ledger-items")[2].clone();
    let original = row.clone();
    row["key"]["pk"] = json!(-0.0);
    row["amountMinor"] = json!(-1250.0);
    assert_eq!(key(&d, &row["key"]).unwrap(), original["key"]);
    assert_eq!(item(&d, &row).unwrap(), original);
    assert_eq!(
        parent(&json!({"kt":"child","pk":"u","loc":[{"kt":"root","lk":-0.0}]}))
            .unwrap()
            .unwrap()["pk"],
        json!(0)
    );
    assert!(row["key"]["pk"].is_f64());
}
