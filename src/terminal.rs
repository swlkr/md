// ANSI escape codes for terminal formatting

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const ITALIC: &str = "\x1b[3m";
pub const UNDERLINE: &str = "\x1b[4m";

pub const FG_RED: &str = "\x1b[31m";
pub const FG_GREEN: &str = "\x1b[32m";
pub const FG_YELLOW: &str = "\x1b[33m";
pub const FG_BLUE: &str = "\x1b[34m";
pub const FG_MAGENTA: &str = "\x1b[35m";
pub const FG_CYAN: &str = "\x1b[36m";
pub const FG_WHITE: &str = "\x1b[37m";
pub const FG_BRIGHT_BLACK: &str = "\x1b[90m";

#[derive(Default, Clone)]
pub struct Style {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub fg_color: Option<Color>,
}

#[derive(Clone, Copy)]
pub enum Color {
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
}

impl Style {
    pub fn bold() -> Self {
        Self { bold: true, ..Default::default() }
    }

    pub fn dim() -> Self {
        Self { dim: true, ..Default::default() }
    }

    pub fn italic() -> Self {
        Self { italic: true, ..Default::default() }
    }

    pub fn underline() -> Self {
        Self { underline: true, ..Default::default() }
    }

    pub fn fg(color: Color) -> Self {
        Self { fg_color: Some(color), ..Default::default() }
    }

    pub fn with_bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn with_dim(mut self) -> Self {
        self.dim = true;
        self
    }

    pub fn with_italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn with_underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn with_fg(mut self, color: Color) -> Self {
        self.fg_color = Some(color);
        self
    }

    pub fn to_ansi(&self) -> String {
        let mut codes = Vec::new();

        if self.bold {
            codes.push(BOLD);
        }
        if self.dim {
            codes.push(DIM);
        }
        if self.italic {
            codes.push(ITALIC);
        }
        if self.underline {
            codes.push(UNDERLINE);
        }
        if let Some(color) = &self.fg_color {
            codes.push(match color {
                Color::Red => FG_RED,
                Color::Green => FG_GREEN,
                Color::Yellow => FG_YELLOW,
                Color::Blue => FG_BLUE,
                Color::Magenta => FG_MAGENTA,
                Color::Cyan => FG_CYAN,
                Color::White => FG_WHITE,
                Color::BrightBlack => FG_BRIGHT_BLACK,
            });
        }

        codes.join("")
    }
}

pub fn styled(text: &str, style: &Style) -> String {
    let ansi = style.to_ansi();
    if ansi.is_empty() {
        text.to_string()
    } else {
        format!("{}{}{}", ansi, text, RESET)
    }
}
