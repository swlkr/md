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
}

#[derive(Debug, Clone)]
pub struct ListItem {
    pub content: Vec<Inline>,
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
