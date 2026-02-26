// Render parsed markdown with terminal formatting

use crate::parser::{Block, Document, Inline, ListItem};
use crate::terminal::{styled, Color, Style};

pub fn render(doc: &Document) -> String {
    let mut output = String::new();

    for (i, block) in doc.blocks.iter().enumerate() {
        output.push_str(&render_block(block));
        if i < doc.blocks.len() - 1 {
            output.push('\n');
        }
    }

    output
}

fn render_block(block: &Block) -> String {
    match block {
        Block::Heading { level, content } => {
            let style = heading_style(*level);
            let prefix = "#".repeat(*level as usize) + " ";
            let text = render_inlines(content, &style);
            format!("{}{}{}\n", style.to_ansi(), prefix, text)
        }
        Block::Paragraph { content } => {
            let text = render_inlines(content, &Style::default());
            format!("{}\n", text)
        }
        Block::CodeBlock { language: _, code } => {
            let style = Style::dim();
            let mut output = String::new();
            for line in code.lines() {
                output.push_str(&styled(line, &style));
                output.push('\n');
            }
            output
        }
        Block::BlockQuote { content } => {
            let prefix_style = Style::fg(Color::Cyan);
            let mut output = String::new();

            for block in content {
                let rendered = render_block(block);
                for line in rendered.lines() {
                    output.push_str(&styled("| ", &prefix_style));
                    output.push_str(line);
                    output.push('\n');
                }
            }
            output
        }
        Block::UnorderedList { items } => {
            render_unordered_list(items)
        }
        Block::OrderedList { items, start } => {
            render_ordered_list(items, *start)
        }
        Block::HorizontalRule => {
            let style = Style::dim();
            format!("{}\n", styled(&"─".repeat(40), &style))
        }
    }
}

fn heading_style(level: u8) -> Style {
    match level {
        1 => Style::bold().with_fg(Color::Cyan),
        2 => Style::bold().with_fg(Color::Green),
        3 => Style::bold().with_fg(Color::Yellow),
        _ => Style::bold(),
    }
}

fn render_unordered_list(items: &[ListItem]) -> String {
    let bullet_style = Style::fg(Color::Cyan);
    let mut output = String::new();

    for item in items {
        output.push_str(&styled("  * ", &bullet_style));
        output.push_str(&render_inlines(&item.content, &Style::default()));
        output.push('\n');
    }

    output
}

fn render_ordered_list(items: &[ListItem], start: usize) -> String {
    let num_style = Style::fg(Color::Cyan);
    let mut output = String::new();

    for (i, item) in items.iter().enumerate() {
        let num = start + i;
        output.push_str(&styled(&format!("  {}. ", num), &num_style));
        output.push_str(&render_inlines(&item.content, &Style::default()));
        output.push('\n');
    }

    output
}

fn render_inlines(inlines: &[Inline], base_style: &Style) -> String {
    let mut output = String::new();

    for inline in inlines {
        match inline {
            Inline::Text(s) => {
                if base_style.to_ansi().is_empty() {
                    output.push_str(s);
                } else {
                    output.push_str(&styled(s, base_style));
                }
            }
            Inline::Bold(inner) => {
                let style = base_style.clone().with_bold();
                output.push_str(&render_inlines(inner, &style));
            }
            Inline::Italic(inner) => {
                let style = base_style.clone().with_italic();
                output.push_str(&render_inlines(inner, &style));
            }
            Inline::Code(s) => {
                let style = Style::fg(Color::Yellow);
                output.push_str(&styled(s, &style));
            }
            Inline::Link { text, url } => {
                let text_style = base_style.clone().with_underline().with_fg(Color::Blue);
                output.push_str(&render_inlines(text, &text_style));
                let url_style = Style::dim();
                output.push_str(&styled(&format!(" ({})", url), &url_style));
            }
        }
    }

    output
}
