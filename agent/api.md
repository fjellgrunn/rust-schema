# Source map · fjell-schema 0.1.0

Check `fjell-schema` in Cargo.lock. The default crate name in source is `fjell_schema`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`Domain`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/src/lib.rs#L18) · declaration
- [`domain`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/src/lib.rs#L127) · declaration
- [`key`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/src/lib.rs#L228) · declaration
- [`item`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/src/lib.rs#L258) · declaration
- [`project`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/src/lib.rs#L333) · declaration
- [`patch`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/src/lib.rs#L348) · declaration

Build a validated Domain from a JSON value, then validate the complete Item. Compare a projected view with the result of applying a permitted patch to the original complete value.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`vectors`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/tests/profile.rs#L7)
- [`nested_zero`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/tests/profile.rs#L31)
- [`projection_and_authorized_patch`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/tests/profile.rs#L55)
- [`leap_and_optional`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/tests/profile.rs#L79)
- [`integral_values_have_one_representation`](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/tests/profile.rs#L92)

The [reference file](https://github.com/fjellgrunn/rust-schema/blob/83c2099ba65be7fe972e04da649d022b0119ef9b/tests/profile.rs) comes from `83c2099ba65be7fe972e04da649d022b0119ef9b`. Its SHA-256 is `162e179c1f16204f1360b69b4ce4a68858d4ec04c8ff86dafe13a3b972703931`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Submit a patch that supplies an owner or a private field outside the view. The request must fail before any write.

[Run the source checks](verify.md) · [Plan an integration](use.md)
