# fjell-schema · Rust

Describe an Item domain in Rust. Validate typed keys and Items, produce a field projection and apply a permitted patch.

[Source release 0.1.0](https://github.com/fjellgrunn/rust-schema/tree/83c2099ba65be7fe972e04da649d022b0119ef9b) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Validate a record and its references

Declare an entry’s ID type, required parent path, fields and reference to a merchant. Validate the full snapshot before import. Return just the permitted fields to a client and use a patch when the client lacks a complete Item.

**Public API** · `Domain`, `domain`, `key`, `item`, `project`, `patch`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-schema = { git = "https://github.com/fjellgrunn/rust-schema", rev = "83c2099ba65be7fe972e04da649d022b0119ef9b" }
```

[API reference](https://getfjell.com/schema.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-schema) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-schema)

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

## Validation order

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
