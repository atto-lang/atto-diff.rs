# Compare semantic symbol manifests

Match symbols by stable ID and distinguish addition, deletion, rename, signature change and body fingerprint change.

## Input

Rows use `old|new ID NAME SIGNATURE FINGERPRINT`. Signatures and fingerprints are opaque single tokens. IDs must be unique within each side.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
id1 renamed get -> read
id2 signature i64 -> i32
id2 implementation changed
id3 added open
```

Run the tests with `cargo test --locked`.

## Current scope

The tool compares supplied symbol facts. Computing semantic identities and body fingerprints from Atto source is future work.

## Input limits

Standard input is limited to 1 MiB.
