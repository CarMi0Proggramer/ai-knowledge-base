use super::*;

const ESCAPE_CHARACTER: char = '\u{1b}';

fn every_line(ui: &Ui) -> Vec<String> {
    vec![
        ui.muted("note"),
        ui.heading("Claude"),
        ui.item("skill", "kb-new-feature (own)"),
    ]
}

#[test]
fn plain_mode_emits_no_escape_codes() {
    let ui = Ui::new(OutputMode::Plain, ColorDepth::TrueColor);
    for line in every_line(&ui) {
        assert!(!line.contains(ESCAPE_CHARACTER), "{line:?}");
    }
}

#[test]
fn styled_mode_emits_escape_codes() {
    let ui = Ui::new(OutputMode::Styled, ColorDepth::TrueColor);
    for line in every_line(&ui) {
        assert!(line.contains(ESCAPE_CHARACTER), "{line:?}");
    }
}

#[test]
fn styled_mode_uses_rgb_codes_with_true_color_and_256_codes_otherwise() {
    let true_color = Ui::new(OutputMode::Styled, ColorDepth::TrueColor);
    let ansi256 = Ui::new(OutputMode::Styled, ColorDepth::Ansi256);
    assert!(true_color.muted("note").contains("38;2;76;29;149"));
    assert!(ansi256.muted("note").contains("38;5;55"));
}

#[test]
fn plain_item_keeps_the_original_format() {
    let ui = Ui::new(OutputMode::Plain, ColorDepth::Ansi256);
    assert_eq!(
        ui.item("skill", "kb-new-feature (own)"),
        "skill: kb-new-feature (own)"
    );
}

#[test]
fn output_mode_is_plain_when_no_color_is_set() {
    let mode = OutputMode::resolve(OutputEnvironment {
        stdout_is_terminal: true,
        no_color_is_set: true,
    });
    assert_eq!(mode, OutputMode::Plain);
}

#[test]
fn output_mode_is_plain_when_stdout_is_not_a_terminal() {
    let mode = OutputMode::resolve(OutputEnvironment {
        stdout_is_terminal: false,
        no_color_is_set: false,
    });
    assert_eq!(mode, OutputMode::Plain);
}

#[test]
fn output_mode_is_styled_on_a_terminal_without_no_color() {
    let mode = OutputMode::resolve(OutputEnvironment {
        stdout_is_terminal: true,
        no_color_is_set: false,
    });
    assert_eq!(mode, OutputMode::Styled);
}

#[test]
fn plain_heading_is_the_bare_title() {
    let ui = Ui::new(OutputMode::Plain, ColorDepth::TrueColor);
    assert_eq!(ui.heading("Kiro"), "Kiro");
}
