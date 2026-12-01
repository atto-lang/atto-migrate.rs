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
