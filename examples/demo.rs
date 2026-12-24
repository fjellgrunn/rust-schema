use fjell_schema::{domain, project, snapshot};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let d = domain(&serde_json::from_str(include_str!(
        "../fixtures/ledger.json"
    ))?)?;
    let rows = snapshot(
        &d,
        &serde_json::from_str(include_str!("../fixtures/ledger-items.json"))?,
    )?;
    println!(
        "{}",
        serde_json::to_string_pretty(&project(&d, &rows[2], "summary")?)?
    );
    Ok(())
}
