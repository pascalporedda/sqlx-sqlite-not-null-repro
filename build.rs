use std::{
    env, fs,
    io::Write,
    path::PathBuf,
    process::{Command, Stdio},
};

fn main() {
    let manifest_dir =
        PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR must be set"));
    let schema_path = manifest_dir.join("schema.sql");
    let db_path = manifest_dir.join("sqlx.db");

    println!("cargo:rerun-if-changed={}", schema_path.display());

    if db_path.exists() {
        fs::remove_file(&db_path).expect("failed to remove previous sqlx.db");
    }

    let schema = fs::read_to_string(&schema_path).expect("failed to read schema.sql");

    let mut child = Command::new("sqlite3")
        .arg(&db_path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("failed to spawn sqlite3");
    child
        .stdin
        .take()
        .expect("sqlite3 stdin must be piped")
        .write_all(schema.as_bytes())
        .expect("failed to send schema to sqlite3");
    let status = child.wait().expect("failed to wait for sqlite3");

    assert!(status.success(), "sqlite3 failed to apply schema.sql");

    println!(
        "cargo:rustc-env=DATABASE_URL=sqlite://{}",
        db_path.display()
    );
}
