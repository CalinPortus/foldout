//! Writes the databases of the check runs: `cargo run --example fixtures -- FOLDER [--large]`.

#[path = "../tests/fixture/mod.rs"]
mod fixture;

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().expect("folder"));
    std::fs::create_dir_all(&dir).unwrap();
    fixture::small().write(&dir.join("small.db"));
    fixture::odd().write(&dir.join("odd.db"));

    let mut f = fixture::small();
    f.title = "No root".into();
    f.decls[0].root = false;
    f.betweenness = false;
    f.write(&dir.join("no-root.db"));

    let mut f = fixture::small();
    f.title = "Newer format".into();
    f.version = "2".into();
    f.write(&dir.join("newer.db"));

    fixture::Fixture::new("Empty").write(&dir.join("empty.db"));
    std::fs::write(
        dir.join("text.db"),
        "this is not a database, it is a text file\n",
    )
    .unwrap();
    let other = dir.join("other.db");
    let _ = std::fs::remove_file(&other);
    rusqlite::Connection::open(&other)
        .unwrap()
        .execute_batch("CREATE TABLE cats (name TEXT);")
        .unwrap();

    if args.next().is_some() {
        fixture::large(60_000, 500_000).write(&dir.join("large.db"));
    }
}
