[![Fjell Schema · Rust. Describe a portable Item.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-schema.jpg)](https://getfjell.com/schema.html?language=rust)

[Field guide](https://getfjell.com/schema.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-schema) · [Connections](https://getfjell.com/architecture.html?language=rust#part-schema) · [Playbook](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell Schema · Rust

> Describe what a complete record must contain. Try a missing required field and a reference to an independent record.

Define an Item once. Validate its exact wire shape, local identifier type,
owner chain, independent references and permitted views. The same domain and
acceptance cases run natively in TypeScript, Python and Rust.

**Source release 0.1.0** · [Specification](https://github.com/fjellgrunn/specification) · [Conformance](https://github.com/fjellgrunn/conformance) · [Playbook](docs/playbooks.md) · [Agent guide](AGENTS.md) · [TypeScript](https://github.com/fjellgrunn/schema) · [Python](https://github.com/fjellgrunn/python-schema)

## Run locally

Rust 1.89+ with Cargo and a system linker.  Run at the repository root.

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo
```

```rust
use fjell_schema::{domain, snapshot, project, patch};
use serde_json::json;

let d = domain(&profile)?;
let rows = snapshot(&d, &records)?;
let card = project(&d, &rows[2], "summary")?;
let edited = patch(&d, &rows[2], &json!({"category":"rail"}), &["category"])?;
```

Inputs are `serde_json::Value`. See [the complete example](examples/demo.rs).

## Which check belongs where?

| Boundary | Function | Guarantee |
| --- | --- | --- |
| Loading configuration | `domain` | Names, integer bounds, ancestor order, references and view declarations agree |
| Reading a single authorized record | `item` | Complete event and data fields, exact key and reference shapes |
| Importing a complete snapshot | `snapshot` | Every parent and referenced key exists, with no duplicate identities |
| Display | `project` | Only the selected scalar fields and typed identity are returned |
| Editing | `patch` | Revalidates an explicit field allow-list against a full record |

`identity` encodes a key as compact JSON. `parent` drops the local key and
promotes the first location. Call `key` with a validated domain to enforce the
route's declared ID type. Pass the same unchanged validated domain to each
operation. Always parse bounded JSON and reject duplicate object members before
validation. A partial page cannot prove snapshot closure.

Authorization, lifecycle policies, uniqueness of a business attribute, view
freshness and write concurrency remain application decisions. A valid reference
identifies a target. Access must be checked separately on every traversal.
This opt-in subset of Fjell 5 uses required scalar fields and key-only
references. It deliberately rejects populated relationships and unknown fields.
See [Cup](fixtures/cup.json), [Ledger](fixtures/ledger.json) and the
[shared positive and negative cases](fixtures/cases.json).



The synthetic Cup and Ledger records are adapted from [example-team](https://github.com/fjellgrunn/example-team/tree/785acd728d555d5a5e91841f5bb22b3ba64e72cc/fixtures) under Apache-2.0.
