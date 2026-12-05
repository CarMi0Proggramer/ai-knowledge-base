pub mod doctor_view;
pub mod plan_view;
pub mod theme;

use self::theme::{ACCENT, ColorDepth, DARK_PURPLE, FAILURE, HIGHLIGHT, PaletteColor, WARNING};
use std::fmt::Display;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputMode {
    Styled,
    Plain,
}

pub struct OutputEnvironment {
    pub stdout_is_terminal: bool,
    pub no_color_is_set: bool,
}

impl OutputEnvironment {
    pub fn detect() -> OutputEnvironment {
        use std::io::IsTerminal;

        OutputEnvironment {
            stdout_is_terminal: std::io::stdout().is_terminal(),
            no_color_is_set: std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()),
        }
    }
}

impl OutputMode {
    pub fn resolve(environment: OutputEnvironment) -> OutputMode {
        if environment.stdout_is_terminal && !environment.no_color_is_set {
            OutputMode::Styled
        } else {
            OutputMode::Plain
        }
    }
}

/// Formats and prints lines according to the output mode.
pub struct Ui {
    mode: OutputMode,
    depth: ColorDepth,
}

impl Ui {
    pub fn new(mode: OutputMode, depth: ColorDepth) -> Ui {
        Ui { mode, depth }
    }

    pub fn detect() -> Ui {
        let mode = OutputMode::resolve(OutputEnvironment::detect());
        Ui::new(mode, ColorDepth::detect())
    }

    pub fn color_depth(&self) -> ColorDepth {
        self.depth
    }

    pub fn accent(&self, text: impl Display) -> String {
        self.paint(ACCENT, text.to_string(), false)
    }

    pub fn warning(&self, text: impl Display) -> String {
        self.paint(WARNING, text.to_string(), false)
    }

    pub fn failure(&self, text: impl Display) -> String {
        self.paint(FAILURE, text.to_string(), false)
    }

    pub fn highlight(&self, text: impl Display) -> String {
        self.paint(HIGHLIGHT, text.to_string(), false)
    }

    pub fn muted(&self, text: impl Display) -> String {
        self.paint(DARK_PURPLE, text.to_string(), false)
    }

    pub fn heading(&self, text: impl Display) -> String {
        self.paint(HIGHLIGHT, text.to_string(), true)
    }

    pub fn item(&self, label: impl Display, value: impl Display) -> String {
        match self.mode {
            OutputMode::Plain => format!("{label}: {value}"),
            OutputMode::Styled => format!(
                "{}{} {}",
                self.paint(ACCENT, label.to_string(), false),
                self.paint(DARK_PURPLE, ":".to_string(), false),
                self.paint(HIGHLIGHT, value.to_string(), false)
            ),
        }
    }

    pub fn print(&self, line: impl Display) {
        println!("{line}");
    }

    pub fn print_error(&self, line: impl Display) {
        eprintln!("{line}");
    }

    fn paint(&self, color: PaletteColor, text: String, bold: bool) -> String {
        match self.mode {
            OutputMode::Plain => text,
            OutputMode::Styled => {
                let style = color.style(self.depth).force_styling(true);
                let style = if bold { style.bold() } else { style };
                style.apply_to(text).to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests;
