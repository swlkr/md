// Render parsed markdown with terminal formatting

use crate::parser::{Alignment, Block, Document, Inline, ListItem, TableCell};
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
        Block::Table {
            headers,
            alignments,
            rows,
        } => render_table(headers, alignments, rows),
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

// Width calculation without ANSI codes
fn visual_width(text: &str) -> usize {
    let mut width = 0;
    let mut in_escape = false;

    for c in text.chars() {
        if c == '\x1b' {
            in_escape = true;
        } else if in_escape && c == 'm' {
            in_escape = false;
        } else if !in_escape {
            width += 1;
        }
    }

    width
}

fn render_inline_plain(inlines: &[Inline]) -> String {
    let mut output = String::new();

    for inline in inlines {
        match inline {
            Inline::Text(s) => output.push_str(s),
            Inline::Bold(inner) => output.push_str(&render_inline_plain(inner)),
            Inline::Italic(inner) => output.push_str(&render_inline_plain(inner)),
            Inline::Code(s) => output.push_str(s),
            Inline::Link { text, url } => {
                output.push_str(&render_inline_plain(text));
                output.push_str(&format!(" ({})", url));
            }
        }
    }

    output
}

fn calculate_column_widths(headers: &[TableCell], rows: &[Vec<TableCell>]) -> Vec<usize> {
    if headers.is_empty() {
        return Vec::new();
    }

    let num_columns = headers.len();
    let mut widths = vec![0; num_columns];

    // Check header widths
    for (i, cell) in headers.iter().enumerate() {
        let text = render_inline_plain(&cell.content);
        widths[i] = widths[i].max(text.len());
    }

    // Check row widths
    for row in rows {
        for (i, cell) in row.iter().enumerate().take(num_columns) {
            let text = render_inline_plain(&cell.content);
            widths[i] = widths[i].max(text.len());
        }
    }

    // Minimum width of 3 per column for readability
    for width in &mut widths {
        *width = (*width).max(3);
    }

    widths
}

fn render_table_cell(cell: &TableCell, width: usize, alignment: Alignment) -> String {
    let rendered = render_inlines(&cell.content, &Style::default());
    let plain = render_inline_plain(&cell.content);
    let content_width = plain.len();

    if content_width >= width {
        return rendered;
    }

    let padding_needed = width - content_width;

    match alignment {
        Alignment::Left => {
            format!("{}{}", rendered, " ".repeat(padding_needed))
        }
        Alignment::Right => {
            format!("{}{}", " ".repeat(padding_needed), rendered)
        }
        Alignment::Center => {
            let left_pad = padding_needed / 2;
            let right_pad = padding_needed - left_pad;
            format!(
                "{}{}{}",
                " ".repeat(left_pad),
                rendered,
                " ".repeat(right_pad)
            )
        }
    }
}

fn pad_content(styled_text: &str, plain_text: &str, width: usize, alignment: Alignment) -> String {
    let content_width = plain_text.len();

    if content_width >= width {
        return styled_text.to_string();
    }

    let padding_needed = width - content_width;

    match alignment {
        Alignment::Left => {
            format!("{}{}", styled_text, " ".repeat(padding_needed))
        }
        Alignment::Right => {
            format!("{}{}", " ".repeat(padding_needed), styled_text)
        }
        Alignment::Center => {
            let left_pad = padding_needed / 2;
            let right_pad = padding_needed - left_pad;
            format!(
                "{}{}{}",
                " ".repeat(left_pad),
                styled_text,
                " ".repeat(right_pad)
            )
        }
    }
}

fn render_table_border(
    column_widths: &[usize],
    style: &Style,
    is_top: bool,
    is_bottom: bool,
) -> String {
    let left = if is_top {
        "┌"
    } else if is_bottom {
        "└"
    } else {
        "├"
    };
    let right = if is_top {
        "┐"
    } else if is_bottom {
        "┘"
    } else {
        "┤"
    };
    let cross = if is_top {
        "┬"
    } else if is_bottom {
        "┴"
    } else {
        "┼"
    };

    let mut border = String::new();
    border.push_str(left);

    for (i, &width) in column_widths.iter().enumerate() {
        border.push_str(&"─".repeat(width + 2)); // +2 for padding spaces

        if i < column_widths.len() - 1 {
            border.push_str(cross);
        }
    }

    border.push_str(right);
    styled(&border, style)
}

fn render_table_separator(
    column_widths: &[usize],
    alignments: &[Alignment],
    style: &Style,
) -> String {
    let mut sep = String::new();
    sep.push_str("├");

    for (i, (&width, &alignment)) in column_widths.iter().zip(alignments.iter()).enumerate() {
        let total_width = width + 2; // +2 for padding

        match alignment {
            Alignment::Left => {
                sep.push(':');
                sep.push_str(&"─".repeat(total_width - 1));
            }
            Alignment::Right => {
                sep.push_str(&"─".repeat(total_width - 1));
                sep.push(':');
            }
            Alignment::Center => {
                sep.push(':');
                sep.push_str(&"─".repeat(total_width - 2));
                sep.push(':');
            }
        }

        if i < column_widths.len() - 1 {
            sep.push_str("┼");
        }
    }

    sep.push_str("┤");
    styled(&sep, style)
}

fn render_table(
    headers: &[TableCell],
    alignments: &[Alignment],
    rows: &[Vec<TableCell>],
) -> String {
    if headers.is_empty() {
        return String::new();
    }

    let column_widths = calculate_column_widths(headers, rows);
    let num_columns = headers.len();

    let mut output = String::new();

    // Styling
    let border_style = Style::dim();
    let header_style = Style::bold();

    // Top border
    output.push_str(&render_table_border(&column_widths, &border_style, true, false));
    output.push('\n');

    // Header row
    output.push_str(&styled("│ ", &border_style));
    for (i, (cell, &width)) in headers.iter().zip(&column_widths).enumerate() {
        let alignment = alignments.get(i).copied().unwrap_or(Alignment::Left);
        let plain = render_inline_plain(&cell.content);

        // Apply header style to the content
        let styled_content = styled(&plain, &header_style);
        // Re-pad since styling changed the string
        let padded = pad_content(&styled_content, &plain, width, alignment);

        output.push_str(&padded);
        output.push_str(&styled(" │", &border_style));

        if i < num_columns - 1 {
            output.push(' ');
        }
    }
    output.push('\n');

    // Separator row
    output.push_str(&render_table_separator(
        &column_widths,
        alignments,
        &border_style,
    ));
    output.push('\n');

    // Data rows
    for row in rows {
        output.push_str(&styled("│ ", &border_style));

        for (i, &width) in column_widths.iter().enumerate() {
            let cell = row.get(i);
            let alignment = alignments.get(i).copied().unwrap_or(Alignment::Left);

            if let Some(cell) = cell {
                let rendered = render_table_cell(cell, width, alignment);
                output.push_str(&rendered);
            } else {
                // Empty cell
                output.push_str(&" ".repeat(width));
            }

            output.push_str(&styled(" │", &border_style));

            if i < num_columns - 1 {
                output.push(' ');
            }
        }
        output.push('\n');
    }

    // Bottom border
    output.push_str(&render_table_border(
        &column_widths,
        &border_style,
        false,
        true,
    ));
    output.push('\n');

    output
}
