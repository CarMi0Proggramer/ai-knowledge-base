use cliclack::{Theme, ThemeState};
use console::{Emoji, Style, style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorDepth {
    TrueColor,
    Ansi256,
}

impl ColorDepth {
    pub fn detect() -> ColorDepth {
        if console::true_colors_enabled() {
            ColorDepth::TrueColor
        } else {
            ColorDepth::Ansi256
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PaletteColor {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub ansi256: u8,
}

impl PaletteColor {
    pub fn style(self, depth: ColorDepth) -> console::Style {
        match depth {
            ColorDepth::TrueColor => {
                console::Style::new().true_color(self.red, self.green, self.blue)
            }
            ColorDepth::Ansi256 => console::Style::new().color256(self.ansi256),
        }
    }
}

pub const ACCENT: PaletteColor = PaletteColor {
    red: 0x7C,
    green: 0x3A,
    blue: 0xED,
    ansi256: 99,
};

pub const DARK_PURPLE: PaletteColor = PaletteColor {
    red: 0x4C,
    green: 0x1D,
    blue: 0x95,
    ansi256: 55,
};

pub const HIGHLIGHT: PaletteColor = PaletteColor {
    red: 0xC4,
    green: 0xB5,
    blue: 0xFD,
    ansi256: 189,
};

pub const WARNING: PaletteColor = PaletteColor {
    red: 0xF5,
    green: 0x9E,
    blue: 0x0B,
    ansi256: 214,
};

pub const FAILURE: PaletteColor = PaletteColor {
    red: 0xEF,
    green: 0x44,
    blue: 0x44,
    ansi256: 203,
};

const RADIO_ACTIVE: Emoji = Emoji("●", ">");
const RADIO_INACTIVE: Emoji = Emoji("○", " ");
const CHECKBOX_SELECTED: Emoji = Emoji("◼", "[+]");
const CHECKBOX_ACTIVE: Emoji = Emoji("◻", "[•]");
const CHECKBOX_INACTIVE: Emoji = Emoji("◻", "[ ]");
const NO_SYMBOL: Emoji = Emoji("", "");

pub struct KbTheme {
    depth: ColorDepth,
}

impl KbTheme {
    pub fn new(depth: ColorDepth) -> KbTheme {
        KbTheme { depth }
    }

    fn accent(&self) -> Style {
        ACCENT.style(self.depth).for_stderr()
    }

    fn dark(&self) -> Style {
        DARK_PURPLE.style(self.depth).for_stderr()
    }

    fn highlight(&self) -> Style {
        HIGHLIGHT.style(self.depth).for_stderr()
    }
}

impl Theme for KbTheme {
    fn bar_color(&self, state: &ThemeState) -> Style {
        match state {
            ThemeState::Active => self.accent(),
            ThemeState::Submit => self.dark(),
            ThemeState::Cancel => Style::new().red().for_stderr(),
            ThemeState::Error(_) => Style::new().yellow().for_stderr(),
        }
    }

    fn state_symbol_color(&self, state: &ThemeState) -> Style {
        match state {
            ThemeState::Submit => self.highlight(),
            _ => self.bar_color(state),
        }
    }

    fn radio_symbol(&self, state: &ThemeState, selected: bool) -> String {
        match state {
            ThemeState::Active if selected => self.accent().apply_to(RADIO_ACTIVE),
            ThemeState::Active => self.dark().apply_to(RADIO_INACTIVE),
            _ => style(NO_SYMBOL),
        }
        .to_string()
    }

    fn checkbox_symbol(&self, state: &ThemeState, selected: bool, active: bool) -> String {
        match state {
            ThemeState::Active | ThemeState::Error(_) => {
                if selected {
                    self.accent().apply_to(CHECKBOX_SELECTED)
                } else if active {
                    self.highlight().apply_to(CHECKBOX_ACTIVE)
                } else {
                    self.dark().apply_to(CHECKBOX_INACTIVE)
                }
            }
            _ => style(NO_SYMBOL),
        }
        .to_string()
    }
}
