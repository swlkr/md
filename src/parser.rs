// Markdown parsing to AST

#[derive(Debug, Clone)]
pub enum Block {
    Heading { level: u8, content: Vec<Inline> },
    Paragraph { content: Vec<Inline> },
    CodeBlock { language: Option<String>, code: String },
    BlockQuote { content: Vec<Block> },
    UnorderedList { items: Vec<ListItem> },
    OrderedList { items: Vec<ListItem>, start: usize },
    HorizontalRule,
    Table {
        headers: Vec<TableCell>,
        alignments: Vec<Alignment>,
        rows: Vec<Vec<TableCell>>,
    },
}

#[derive(Debug, Clone)]
pub struct ListItem {
    pub content: Vec<Inline>,
}

#[derive(Debug, Clone)]
pub struct TableCell {
    pub content: Vec<Inline>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub enum Inline {
    Text(String),
    Bold(Vec<Inline>),
    Italic(Vec<Inline>),
    Code(String),
    Link { text: Vec<Inline>, url: String },
}

#[derive(Debug)]
pub struct Document {
    pub blocks: Vec<Block>,
}

pub fn parse(input: &str) -> Document {
    let lines: Vec<&str> = input.lines().collect();
    let blocks = parse_blocks(&lines);
    Document { blocks }
}

fn parse_blocks(lines: &[&str]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];

        // Skip empty lines
        if line.trim().is_empty() {
            i += 1;
            continue;
        }

        // Try heading
        if let Some(block) = try_parse_heading(line) {
            blocks.push(block);
            i += 1;
            continue;
        }

        // Try horizontal rule
        if try_parse_horizontal_rule(line) {
            blocks.push(Block::HorizontalRule);
            i += 1;
            continue;
        }

        // Try code block
        if line.trim_start().starts_with("```") {
            let (block, consumed) = parse_code_block(&lines[i..]);
            blocks.push(block);
            i += consumed;
            continue;
        }

        // Try blockquote
        if line.trim_start().starts_with('>') {
            let (block, consumed) = parse_blockquote(&lines[i..]);
            blocks.push(block);
            i += consumed;
            continue;
        }

        // Try table (requires lookahead for separator row)
        if is_table_line(line) && i + 1 < lines.len() && is_table_separator(lines[i + 1]) {
            let (block, consumed) = parse_table(&lines[i..]);
            blocks.push(block);
            i += consumed;
            continue;
        }

        // Try unordered list
        if is_unordered_list_item(line) {
            let (block, consumed) = parse_unordered_list(&lines[i..]);
            blocks.push(block);
            i += consumed;
            continue;
        }

        // Try ordered list
        if is_ordered_list_item(line) {
            let (block, consumed) = parse_ordered_list(&lines[i..]);
            blocks.push(block);
            i += consumed;
            continue;
        }

        // Default: paragraph
        let (block, consumed) = parse_paragraph(&lines[i..]);
        blocks.push(block);
        i += consumed;
    }

    blocks
}

fn try_parse_heading(line: &str) -> Option<Block> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') {
        return None;
    }

    let mut level = 0u8;
    for c in trimmed.chars() {
        if c == '#' {
            level += 1;
        } else {
            break;
        }
    }

    if level > 6 || level == 0 {
        return None;
    }

    // Must have space after #
    let rest = &trimmed[level as usize..];
    if !rest.starts_with(' ') && !rest.is_empty() {
        return None;
    }

    let content_str = rest.trim();
    let content = parse_inline(content_str);

    Some(Block::Heading { level, content })
}

fn try_parse_horizontal_rule(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.len() < 3 {
        return false;
    }

    let chars: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.is_empty() {
        return false;
    }

    let first = chars[0];
    if first != '-' && first != '*' && first != '_' {
        return false;
    }

    chars.len() >= 3 && chars.iter().all(|&c| c == first)
}

fn parse_code_block(lines: &[&str]) -> (Block, usize) {
    let first_line = lines[0].trim_start();
    let language = first_line.strip_prefix("```").map(|s| {
        let lang = s.trim();
        if lang.is_empty() { None } else { Some(lang.to_string()) }
    }).flatten();

    let mut code_lines = Vec::new();
    let mut i = 1;

    while i < lines.len() {
        let line = lines[i];
        if line.trim_start().starts_with("```") {
            i += 1;
            break;
        }
        code_lines.push(line);
        i += 1;
    }

    let code = code_lines.join("\n");
    (Block::CodeBlock { language, code }, i)
}

fn parse_blockquote(lines: &[&str]) -> (Block, usize) {
    let mut quote_lines = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if let Some(rest) = line.trim_start().strip_prefix('>') {
            let content = rest.strip_prefix(' ').unwrap_or(rest);
            quote_lines.push(content);
            i += 1;
        } else if line.trim().is_empty() && i + 1 < lines.len() && lines[i + 1].trim_start().starts_with('>') {
            quote_lines.push("");
            i += 1;
        } else {
            break;
        }
    }

    let inner_content = quote_lines.join("\n");
    let inner_blocks = parse(&inner_content).blocks;
    (Block::BlockQuote { content: inner_blocks }, i)
}

fn is_unordered_list_item(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ")
}

fn is_ordered_list_item(line: &str) -> bool {
    let trimmed = line.trim_start();
    let mut chars = trimmed.chars().peekable();

    // Must start with digit
    if !chars.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return false;
    }

    // Consume digits
    while chars.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        chars.next();
    }

    // Must have . and space
    chars.next() == Some('.') && chars.next() == Some(' ')
}

fn is_table_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.contains('|') && trimmed.chars().filter(|&c| c == '|').count() >= 2
}

fn is_table_separator(line: &str) -> bool {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return false;
    }

    // Split by pipes and check each segment
    let segments: Vec<&str> = trimmed.split('|').collect();
    if segments.len() < 3 {
        // Need at least |---|---| which splits into ["", "---", "---", ""]
        return false;
    }

    // Each non-empty segment must be dashes with optional colons
    segments
        .iter()
        .filter(|s| !s.is_empty())
        .all(|s| {
            let cleaned = s.trim();
            if cleaned.is_empty() {
                return false;
            }
            // Check if it's dashes with optional leading/trailing colons
            let mut chars = cleaned.chars();
            let first = chars.next();

            // Build the core (without potential colons)
            let mut core = String::new();
            let mut has_trailing_colon = false;

            if first == Some(':') {
                // Has leading colon, rest goes to core
                for ch in chars {
                    if ch == ':' {
                        has_trailing_colon = true;
                    } else {
                        core.push(ch);
                    }
                }
            } else {
                // No leading colon
                if let Some(ch) = first {
                    core.push(ch);
                }
                for ch in chars {
                    if ch == ':' {
                        has_trailing_colon = true;
                    } else if !has_trailing_colon {
                        core.push(ch);
                    }
                }
            }

            // Core must be all dashes and whitespace
            !core.is_empty() && core.chars().all(|c| c == '-' || c.is_whitespace())
        })
}

fn parse_unordered_list(lines: &[&str]) -> (Block, usize) {
    let mut items = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if !is_unordered_list_item(line) {
            if line.trim().is_empty() {
                i += 1;
                if i < lines.len() && is_unordered_list_item(lines[i]) {
                    continue;
                }
            }
            break;
        }

        let trimmed = line.trim_start();
        let content_str = &trimmed[2..]; // Skip "- " or "* " or "+ "
        let content = parse_inline(content_str);
        items.push(ListItem { content });
        i += 1;
    }

    (Block::UnorderedList { items }, i)
}

fn parse_ordered_list(lines: &[&str]) -> (Block, usize) {
    let mut items = Vec::new();
    let mut i = 0;
    let mut start = 1;

    while i < lines.len() {
        let line = lines[i];
        if !is_ordered_list_item(line) {
            if line.trim().is_empty() {
                i += 1;
                if i < lines.len() && is_ordered_list_item(lines[i]) {
                    continue;
                }
            }
            break;
        }

        let trimmed = line.trim_start();

        // Parse the number
        let dot_pos = trimmed.find('.').unwrap();
        let num: usize = trimmed[..dot_pos].parse().unwrap_or(1);
        if items.is_empty() {
            start = num;
        }

        let content_str = &trimmed[dot_pos + 2..]; // Skip "N. "
        let content = parse_inline(content_str);
        items.push(ListItem { content });
        i += 1;
    }

    (Block::OrderedList { items, start }, i)
}

fn parse_table(lines: &[&str]) -> (Block, usize) {
    if lines.len() < 3 {
        // Fallback - shouldn't happen if detection is correct
        return parse_paragraph(lines);
    }

    // Parse header row
    let header_line = lines[0];
    let headers = parse_table_row(header_line);
    let num_columns = headers.len();

    // Parse separator and extract alignments
    let separator_line = lines[1];
    let alignments = parse_alignments(separator_line, num_columns);

    // Parse data rows
    let mut rows = Vec::new();
    let mut i = 2;

    while i < lines.len() {
        let line = lines[i];

        // Stop at empty line or non-table line
        if line.trim().is_empty() || !is_table_line(line) {
            break;
        }

        let row_cells = parse_table_row(line);
        rows.push(row_cells);
        i += 1;
    }

    (
        Block::Table {
            headers,
            alignments,
            rows,
        },
        i,
    )
}

fn parse_table_row(line: &str) -> Vec<TableCell> {
    let trimmed = line.trim();

    // Remove leading and trailing pipes if present
    let content = trimmed
        .strip_prefix('|')
        .unwrap_or(trimmed)
        .strip_suffix('|')
        .unwrap_or(trimmed);

    // Split by unescaped pipes
    let mut cells = Vec::new();
    let mut current_cell = String::new();
    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() && chars[i + 1] == '|' {
            // Escaped pipe
            current_cell.push('|');
            i += 2;
        } else if chars[i] == '|' {
            // Cell boundary
            let cell_content = parse_inline(current_cell.trim());
            cells.push(TableCell {
                content: cell_content,
            });
            current_cell.clear();
            i += 1;
        } else {
            current_cell.push(chars[i]);
            i += 1;
        }
    }

    // Don't forget last cell
    if !current_cell.is_empty() || !cells.is_empty() {
        let cell_content = parse_inline(current_cell.trim());
        cells.push(TableCell {
            content: cell_content,
        });
    }

    cells
}

fn parse_alignments(line: &str, num_columns: usize) -> Vec<Alignment> {
    let trimmed = line.trim();
    let content = trimmed
        .strip_prefix('|')
        .unwrap_or(trimmed)
        .strip_suffix('|')
        .unwrap_or(trimmed);

    let segments: Vec<&str> = content.split('|').collect();
    let mut alignments = Vec::new();

    for segment in segments.iter() {
        let s = segment.trim();
        if s.is_empty() {
            continue;
        }

        let has_left_colon = s.starts_with(':');
        let has_right_colon = s.ends_with(':');

        let alignment = match (has_left_colon, has_right_colon) {
            (true, true) => Alignment::Center,
            (false, true) => Alignment::Right,
            _ => Alignment::Left, // Default and explicit left
        };

        alignments.push(alignment);
    }

    // Pad with Left alignment if needed
    while alignments.len() < num_columns {
        alignments.push(Alignment::Left);
    }

    alignments
}

fn parse_paragraph(lines: &[&str]) -> (Block, usize) {
    let mut para_lines = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            break;
        }
        // Stop if we hit another block element
        if try_parse_heading(line).is_some()
            || try_parse_horizontal_rule(line)
            || line.trim_start().starts_with("```")
            || line.trim_start().starts_with('>')
            || is_unordered_list_item(line)
            || is_ordered_list_item(line)
        {
            break;
        }
        para_lines.push(line);
        i += 1;
    }

    let text = para_lines.join(" ");
    let content = parse_inline(&text);
    (Block::Paragraph { content }, i.max(1))
}

pub fn parse_inline(text: &str) -> Vec<Inline> {
    let mut result = Vec::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut current_text = String::new();

    while i < chars.len() {
        let c = chars[i];

        match c {
            '\\' if i + 1 < chars.len() => {
                // Escape sequence
                current_text.push(chars[i + 1]);
                i += 2;
            }
            '*' | '_' => {
                // Check for bold (**) or italic (*)
                let is_double = i + 1 < chars.len() && chars[i + 1] == c;

                if is_double {
                    // Bold
                    if let Some((inner, consumed)) = parse_delimited(&chars[i + 2..], &[c, c]) {
                        if !current_text.is_empty() {
                            result.push(Inline::Text(std::mem::take(&mut current_text)));
                        }
                        result.push(Inline::Bold(parse_inline(&inner)));
                        i += 2 + consumed + 2;
                        continue;
                    }
                } else {
                    // Italic
                    if let Some((inner, consumed)) = parse_delimited(&chars[i + 1..], &[c]) {
                        if !current_text.is_empty() {
                            result.push(Inline::Text(std::mem::take(&mut current_text)));
                        }
                        result.push(Inline::Italic(parse_inline(&inner)));
                        i += 1 + consumed + 1;
                        continue;
                    }
                }
                current_text.push(c);
                i += 1;
            }
            '`' => {
                // Inline code
                if let Some((inner, consumed)) = parse_delimited(&chars[i + 1..], &['`']) {
                    if !current_text.is_empty() {
                        result.push(Inline::Text(std::mem::take(&mut current_text)));
                    }
                    result.push(Inline::Code(inner));
                    i += 1 + consumed + 1;
                    continue;
                }
                current_text.push(c);
                i += 1;
            }
            '[' => {
                // Link: [text](url)
                if let Some((link_text, url, consumed)) = parse_link(&chars[i..]) {
                    if !current_text.is_empty() {
                        result.push(Inline::Text(std::mem::take(&mut current_text)));
                    }
                    result.push(Inline::Link {
                        text: parse_inline(&link_text),
                        url,
                    });
                    i += consumed;
                    continue;
                }
                current_text.push(c);
                i += 1;
            }
            _ => {
                current_text.push(c);
                i += 1;
            }
        }
    }

    if !current_text.is_empty() {
        result.push(Inline::Text(current_text));
    }

    result
}

fn parse_delimited(chars: &[char], delimiter: &[char]) -> Option<(String, usize)> {
    let mut content = String::new();
    let mut i = 0;

    while i < chars.len() {
        // Check for delimiter match
        if i + delimiter.len() <= chars.len() {
            let matches = delimiter.iter().enumerate().all(|(j, &d)| chars[i + j] == d);
            if matches {
                return Some((content, i));
            }
        }

        // Handle escape
        if chars[i] == '\\' && i + 1 < chars.len() {
            content.push(chars[i + 1]);
            i += 2;
        } else {
            content.push(chars[i]);
            i += 1;
        }
    }

    None
}

fn parse_link(chars: &[char]) -> Option<(String, String, usize)> {
    if chars.is_empty() || chars[0] != '[' {
        return None;
    }

    let mut i = 1;
    let mut text = String::new();
    let mut bracket_depth = 1;

    // Find matching ]
    while i < chars.len() && bracket_depth > 0 {
        match chars[i] {
            '[' => bracket_depth += 1,
            ']' => bracket_depth -= 1,
            '\\' if i + 1 < chars.len() => {
                text.push(chars[i + 1]);
                i += 2;
                continue;
            }
            _ => {}
        }
        if bracket_depth > 0 {
            text.push(chars[i]);
        }
        i += 1;
    }

    if bracket_depth != 0 {
        return None;
    }

    // Expect (url)
    if i >= chars.len() || chars[i] != '(' {
        return None;
    }
    i += 1;

    let mut url = String::new();
    let mut paren_depth = 1;

    while i < chars.len() && paren_depth > 0 {
        match chars[i] {
            '(' => paren_depth += 1,
            ')' => paren_depth -= 1,
            _ => {}
        }
        if paren_depth > 0 {
            url.push(chars[i]);
        }
        i += 1;
    }

    if paren_depth != 0 {
        return None;
    }

    Some((text, url, i))
}
