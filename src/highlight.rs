const KEYWORDS: &[&str] = &[
    "let", "mut", "fn", "struct", "enum", "impl", "pub", "use", "match", "if", "else", "for", "while", "loop",
    "return", "break", "continue", "where", "trait", "type", "const", "static", "ref", "self", "Self", "super",
    "crate", "mod", "as", "in", "move", "async", "await", "dyn", "unsafe", "extern", "true", "false",
];

const RUST_TYPES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64", "bool",
    "char", "str", "String", "Vec", "Option", "Result", "Box", "HashMap", "HashSet", "Some", "None", "Ok", "Err",
];

/// Rust source as HTML with the theme's token colours; everything else is escaped.
pub fn highlight_rust(code: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = code.chars().collect();
    let len = chars.len();
    let mut i = 0;

    while i < len {
        let ch = chars[i];

        // String literal
        if ch == '"' {
            result.push_str("<span class=\"text-[#4cf490b3]\">");
            result.push_str("&quot;");
            i += 1;
            while i < len {
                let c = chars[i];
                if c == '\\' && i + 1 < len {
                    result.push('\\');
                    i += 1;
                    match chars[i] {
                        '<' => result.push_str("&lt;"),
                        '>' => result.push_str("&gt;"),
                        '&' => result.push_str("&amp;"),
                        other => result.push(other),
                    }
                    i += 1;
                } else if c == '"' {
                    result.push_str("&quot;");
                    i += 1;
                    break;
                } else {
                    match c {
                        '<' => result.push_str("&lt;"),
                        '>' => result.push_str("&gt;"),
                        '&' => result.push_str("&amp;"),
                        _ => result.push(c),
                    }
                    i += 1;
                }
            }
            result.push_str("</span>");
        }
        // Comment
        else if ch == '/' && i + 1 < len && chars[i + 1] == '/' {
            result.push_str("<span class=\"text-zinc-600\">");
            while i < len && chars[i] != '\n' {
                match chars[i] {
                    '<' => result.push_str("&lt;"),
                    '>' => result.push_str("&gt;"),
                    '&' => result.push_str("&amp;"),
                    c => result.push(c),
                }
                i += 1;
            }
            result.push_str("</span>");
        }
        // Word
        else if ch.is_alphabetic() || ch == '_' {
            let mut word = String::new();
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                word.push(chars[i]);
                i += 1;
            }
            // Macro (word!)
            if i < len && chars[i] == '!' {
                result.push_str("<span class=\"text-[#02befacc]\">");
                result.push_str(&word);
                result.push('!');
                result.push_str("</span>");
                i += 1;
            } else if KEYWORDS.contains(&word.as_str()) {
                result.push_str("<span class=\"text-[#a880ffcc]\">");
                result.push_str(&word);
                result.push_str("</span>");
            } else if RUST_TYPES.contains(&word.as_str()) {
                result.push_str("<span class=\"text-[#00ccb4b3]\">");
                result.push_str(&word);
                result.push_str("</span>");
            } else {
                result.push_str(&word);
            }
        }
        // Number
        else if ch.is_ascii_digit() {
            result.push_str("<span class=\"text-[#fbdc8ee6]\">");
            while i < len && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == '_') {
                result.push(chars[i]);
                i += 1;
            }
            result.push_str("</span>");
        }
        // HTML entities
        else if ch == '<' {
            result.push_str("&lt;");
            i += 1;
        } else if ch == '>' {
            result.push_str("&gt;");
            i += 1;
        } else if ch == '&' {
            result.push_str("&amp;");
            i += 1;
        }
        // Other
        else {
            result.push(ch);
            i += 1;
        }
    }

    result
}
