use anyhow::Context;
use sqlx::SqlitePool;

#[derive(Debug)]
struct SessionGroup {
    prop_a: String,
    prop_b: i64,
    prop_c: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let database_url = env!("DATABASE_URL");
    let pool = SqlitePool::connect(database_url)
        .await
        .with_context(|| format!("failed to connect to {database_url}"))?;

    sqlx::query!("DELETE FROM session_group")
        .execute(&pool)
        .await
        .context("resetting session_group for a deterministic repro")?;

    let valid_insert = sqlx::query!(
        r#"
        INSERT INTO session_group (prop_a, prop_b, prop_c)
        VALUES (?, ?, ?)
        "#,
        "ok",
        1_i64,
        "present",
    )
    .execute(&pool)
    .await
    .context("full insert should succeed")?;

    println!(
        "full insert rows_affected = {}",
        valid_insert.rows_affected()
    );

    let partial_insert = sqlx::query!(
        r#"
        INSERT INTO session_group (prop_a, prop_b)
        VALUES (?, ?)
        "#,
        "test1",
        123_i64,
    )
    .execute(&pool)
    .await;

    println!("partial insert runtime result = {partial_insert:#?}");

    let rows = sqlx::query_as!(
        SessionGroup,
        r#"
        SELECT prop_a, prop_b, prop_c
        FROM session_group
        ORDER BY rowid
        "#
    )
    .fetch_all(&pool)
    .await
    .context("reading session_group rows")?;

    let persisted_rows = rows
        .iter()
        .map(|row| format!("{}:{}:{}", row.prop_a, row.prop_b, row.prop_c))
        .collect::<Vec<_>>();

    println!("persisted rows = {persisted_rows:#?}");

    let row_count = sqlx::query_scalar!(r#"SELECT COUNT(*) as "count!: i64" FROM session_group"#)
        .fetch_one(&pool)
        .await
        .context("counting rows")?;

    println!("row count = {row_count}");

    Ok(())
}
