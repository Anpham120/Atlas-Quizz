use app::imports::{Key, parse};

#[test]
fn reads_bom_crlf_markdown_multiline_and_structural_markers() {
    let preview = parse(include_str!("fixtures/import-valid.txt"));
    assert_eq!(preview.total, 2);
    assert!(preview.errors.is_empty(), "{:?}", preview.errors);
    assert_eq!(preview.questions[0].line, 2);
    let first = &preview.questions[0].question;
    assert_eq!(first.correct_option, Key::B);
    assert!(first.content.contains("A. Dòng bên trong code"));
    assert!(first.content.contains("Câu 20: Cũng ở trong code"));
    assert!(
        first
            .explanation
            .as_deref()
            .unwrap()
            .contains("A. trong khối công thức")
    );
    assert_eq!(preview.questions[1].question.correct_option, Key::A);
    let nfd = "Ca\u{0302}u 1: Hai\n*A. Một\nB. Hai\nC. Ba\nD. Bốn";
    assert_eq!(parse(nfd).questions.len(), 1);
}

#[test]
fn reports_missing_and_duplicate_options_and_missing_or_multiple_keys() {
    let preview = parse(
        "Câu 1: Thiếu D\nA. Một\nA. Trùng\nB. Hai\nC. Ba\n\nCâu 2: Hai đáp án\n*A. Một\n*B. Hai\nC. Ba\nD. Bốn\nCâu 3 thiếu dấu\nA. Một",
    );
    assert!(preview.questions.is_empty());
    assert_eq!(preview.total, 3);
    for (line, field) in [
        (1, "D"),
        (3, "A"),
        (1, "correct_option"),
        (9, "correct_option"),
        (12, "header"),
    ] {
        assert!(
            preview
                .errors
                .iter()
                .any(|entry| entry.line == line && entry.field == field),
            "{:?}",
            preview.errors
        );
    }
    assert!(
        parse("Câu 1: A\n~~~js\nA. vẫn trong khối")
            .errors
            .iter()
            .any(|entry| entry.line == 2)
    );
}

#[test]
fn warns_about_duplicate_content_without_dropping_questions() {
    let preview = parse("Câu 1: Bốn\n*A. A\nB. B\nC. C\nD. D\nCâu 2: Bốn\n*A. E\nB. F\nC. G\nD. H");
    assert_eq!(preview.questions.len(), 2);
    assert_eq!(preview.warnings.len(), 1);
    assert_eq!(preview.warnings[0].line, 6);
}
