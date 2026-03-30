# sqlx + SQLite repro: missing NOT NULL column not caught at compile time

This repository reproduces a specific behavior with `sqlx` compile-time macros and SQLite:

- The table has three required columns (`NOT NULL`, no default value).
- The code uses `sqlx::query!`, `sqlx::query_as!`, and `sqlx::query_scalar!`.
- A partial `INSERT` that omits one required column still compiles.
- SQLite rejects that `INSERT` only at runtime.

## Run

Requires `sqlite3` on `PATH`.

```bash
cargo run
```

## Expected result

The crate compiles successfully. At runtime:

- the full insert succeeds
- the partial insert fails with `NOT NULL constraint failed: session_group.prop_c`

This shows that SQLx validates SQL syntax, bind parameter count/types, and result-column mapping, but does not prove relational constraints such as "every omitted column must have a default".
