# Rewrite identifier tokens in Atto source

Apply one source-level identifier spelling change while preserving comments, strings, whitespace and identifier substrings. Output goes to stdout.

## Input

Pass the old and new ASCII identifiers. The lexer recognizes line comments, nested block comments, and single- or double-quoted strings with escapes.

## Run

```sh
cargo run --locked -- old renamed < examples/input.txt
```

Expected stdout:

```text
val renamed = old_fn("old"); // old
/* old /* nested old */ */
renamed();
```

Run the tests with `cargo test --locked`.

## Current scope

This migration handles lexical spelling changes. It does not resolve symbols or decide whether a change is semantically valid.

## Input limits

Standard input is limited to 1 MiB.

Identifiers are limited to 256 bytes and output to 4 MiB. Non-ASCII token neighbors are left intact.

## CLI contract

Standalone source invocation: `cargo run --locked -- OLD NEW < INPUT`. Performs a bounded lexical identifier rewrite to stdout, not semantic migration or in-place source changes. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
