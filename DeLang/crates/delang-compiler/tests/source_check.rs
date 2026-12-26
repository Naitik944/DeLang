use delang_compiler::check_source_file;
use std::path::Path;

#[test]
fn accepts_dela_extension_and_reads_file() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/hello.dela");
    assert!(check_source_file(&path).is_ok());
}

#[test]
fn rejects_other_extensions() {
    assert!(check_source_file(Path::new("program.py")).is_err());
}
