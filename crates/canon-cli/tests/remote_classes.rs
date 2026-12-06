//! F8 of `canon-0-51-remote-mode`: remote mode judges every operation that writes (`canon_cli::remote::CLASSES`): a new
//! writer fails this test until it is classified, and a row names an operation that exists.

#[test]
fn remote_release051_22_every_writer_is_classified_and_every_row_names_an_operation() {
    assert_eq!(canon_cli::remote::unclassified(), Vec::<&str>::new(), "operations that write and that remote mode does not judge");
    let stray: Vec<&str> = canon_cli::remote::CLASSES.iter().map(|(path, ..)| *path).filter(|path| !canon_cli::schema::META.iter().any(|row| row.path == *path)).collect();
    assert_eq!(stray, Vec::<&str>::new(), "rows that name no operation");
}
