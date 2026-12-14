# jptr-resolver

A small JSON Pointer resolver I wrote while learning how RFC 6901 works. Point it at a document and a pointer, and it prints whatever value the path lands on.

## Why

I kept reaching for `jq` and wanted to see the plain path form instead. The pointer syntax is short once you know the two escape rules.

```
cargo run -- fixtures/hosts.json /items/0/name
```

## What it does

- Parses JSON with a hand-written recursive descent parser, std only.
- Splits a pointer on `/` and unescapes `~1` to `/` and `~0` to `~`.
- An empty pointer returns the whole document.
- Arrays take decimal indexes; `-` (the append token) is rejected.
- Prints the resolved value as compact JSON on one line.

## Errors

Every failure is a variant of `PointerError`, so messages stay short:

- `no member named "user"` when an object key is missing
- `index 4 is out of bounds` when an array index is too large
- `cannot descend into string` when the path walks past a leaf

Exit codes: `0` success, `1` parse or resolution error, `2` wrong usage.

## Notes and limits

- No URI fragment form (`#/items/0`) yet; plain pointers only.
- Numbers are parsed as `f64`, so huge integers lose precision.
- Duplicate keys: lookup returns the first match, printing keeps document order.

## Tests

```
cargo test
```

Unit tests sit next to the code in `src/json.rs` and `src/pointer.rs`.
