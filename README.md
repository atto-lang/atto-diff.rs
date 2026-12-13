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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Compares supplied symbol manifests by stable ID, signature and fingerprint; does not derive identities from source or merge code. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
