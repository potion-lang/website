//! Colours code while the site is built, so that pages need no script for it.
//! It looks at words and signs only, not at the grammar: most code in the
//! documentation is a piece of a file, which a parser would not take.

/// Text for HTML, also inside a quoted attribute.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

const POTION: &str = "after as assert break call cast const continue defer else export extern elixir false for function idle_timeout if in \
    inline interface let manual match migrate module namespace native partial pattern pure raise receive receives return rust server spawn \
    spawn_link struct supervisor true try type unchecked use while";
const POTION_TYPES: &str = "atom bool bytes float int int64 json list map number pid ref regex stream string task unknown void";

/// How a language other than Potion is written.
struct Language {
    comment: &'static str,
    /// The quotes of a string, and those of an atom (Erlang's `'a b'`).
    quotes: &'static str,
    atom_quote: Option<char>,
    keywords: &'static str,
    any_case: bool,
}

fn language(name: &str) -> Option<Language> {
    let plain = Language { comment: "#", quotes: "\"'", atom_quote: None, keywords: "", any_case: false };
    Some(match name {
        "bash" | "sh" => plain,
        "toml" => Language { keywords: "true false", ..plain },
        "elixir" => Language { quotes: "\"", keywords: "def defmodule defp do end fn if case cond alias import use true false nil when", ..plain },
        "erlang" => Language { comment: "%", quotes: "\"", atom_quote: Some('\''), keywords: "case of end fun if when receive after try catch", ..plain },
        "sql" => Language {
            comment: "--",
            quotes: "'",
            keywords: "add alter and as by check column create default delete extension foreign from group index insert into join key left not null on or \
                order primary references returning select set table type unique update values where",
            any_case: true,
            ..plain
        },
        _ => return None,
    })
}

/// The code as HTML. Code in a language that is not known stays as it is.
pub fn highlight(name: &str, code: &str) -> String {
    if name == "potion" {
        let mut p = Potion { code, out: String::new() };
        p.code_from(0, None);
        return p.out;
    }
    match language(name) {
        Some(l) => other(&l, code),
        None => escape(code),
    }
}

fn span(out: &mut String, kind: &str, text: &str) {
    *out += &format!("<span class=\"t-{kind}\">{}</span>", escape(text));
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The length of the start of `text` whose characters all fit.
fn length(text: &str, fits: impl Fn(char) -> bool) -> usize {
    text.find(|c| !fits(c)).unwrap_or(text.len())
}

/// The length of a string from its opening quote on, up to the closing quote
/// or the line's end.
fn quoted(text: &str, quote: char) -> usize {
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '\n' => return at,
            _ if c == quote => return at + c.len_utf8(),
            _ => {}
        }
    }
    text.len()
}

/// The length of a number: `60_000`, `0xff`, `3.14`, but only `1` of `1..9`.
fn number(text: &str) -> usize {
    let whole = length(text, is_word);
    let rest = &text[whole..];
    match rest.strip_prefix('.') {
        Some(after) if after.starts_with(|c: char| c.is_ascii_digit()) => whole + 1 + length(after, is_word),
        _ => whole,
    }
}

struct Potion<'a> {
    code: &'a str,
    out: String,
}

/// Where the code of a `${...}` ends.
struct Hole {
    one_line: bool,
}

impl Potion<'_> {
    /// Colours from `at` on, and gives where it stopped: the end, or the `}`
    /// (or line's end) that closes a hole.
    fn code_from(&mut self, mut at: usize, hole: Option<Hole>) -> usize {
        let code = self.code;
        let mut depth = 0;
        while let Some(c) = code[at..].chars().next() {
            let text = &code[at..];
            let before = code[..at].chars().next_back();
            let (kind, long) = if text.starts_with("//") {
                ("comment", length(text, |c| c != '\n'))
            } else if text.starts_with("r\"") {
                ("string", {
                    let end = 1 + quoted(&text[1..], '"');
                    end + length(&text[end..], |c| c.is_ascii_lowercase())
                })
            } else if c == '"' {
                at = self.string(at);
                continue;
            } else if c == '#' && text[1..].starts_with('"') {
                ("atom", 1 + quoted(&text[1..], '"'))
            } else if c == '#' && text[1..].starts_with(|c: char| c.is_alphabetic() || c == '_') {
                let end = 1 + length(&text[1..], is_word);
                ("atom", end + usize::from(text[end..].starts_with(['?', '!'])))
            } else if c == '@' && text[1..].starts_with(char::is_alphabetic) {
                ("keyword", 1 + length(&text[1..], |c| is_word(c) || c == '.'))
            } else if c.is_ascii_digit() {
                ("number", number(text))
            } else if is_word(c) {
                let end = length(text, is_word);
                let word = &text[..end];
                let named = |list: &str| list.split_whitespace().any(|w| w == word);
                let kind = if before == Some('.') && !c.is_uppercase() && !code[..at].ends_with("..") {
                    ""
                } else if named(POTION) && !text[end..].starts_with(':')
                    || word == "test" && text[end..].trim_start().starts_with('"')
                    || matches!(word, "sql" | "html") && text[end..].starts_with('"')
                {
                    "keyword"
                } else if named(POTION_TYPES) || c.is_uppercase() {
                    "type"
                } else {
                    ""
                };
                (kind, end)
            } else {
                match (c, &hole) {
                    ('}', Some(_)) if depth == 0 => return at,
                    ('\n', Some(Hole { one_line: true })) => return at,
                    ('{', _) => depth += 1,
                    ('}', _) => depth -= 1,
                    _ => {}
                }
                ("", c.len_utf8())
            };
            if kind.is_empty() {
                self.out += &escape(&text[..long]);
            } else {
                span(&mut self.out, kind, &text[..long]);
            }
            at += long;
        }
        at
    }

    /// Colours the string that starts at `start`, the code in its `${...}` as
    /// code, and gives where it ends.
    fn string(&mut self, start: usize) -> usize {
        let code = self.code;
        let quotes = if code[start..].starts_with("\"\"\"") { "\"\"\"" } else { "\"" };
        let one_line = quotes == "\"" && !["sql", "html"].iter().any(|s| code[..start].ends_with(s));
        let mut from = start;
        let mut at = start + quotes.len();
        while let Some(c) = code[at..].chars().next() {
            let text = &code[at..];
            if c == '\\' {
                at += 1 + text[1..].chars().next().map_or(0, char::len_utf8);
            } else if text.starts_with("${") {
                span(&mut self.out, "string", &code[from..at]);
                span(&mut self.out, "hole", "${");
                at = self.code_from(at + 2, Some(Hole { one_line }));
                from = at;
                if code[at..].starts_with('}') {
                    span(&mut self.out, "hole", "}");
                    at += 1;
                    from = at;
                } else if one_line {
                    return at;
                }
            } else if text.starts_with(quotes) {
                at += quotes.len();
                break;
            } else if c == '\n' && one_line {
                break;
            } else {
                at += c.len_utf8();
            }
        }
        if at > from {
            span(&mut self.out, "string", &code[from..at]);
        }
        at
    }
}

fn other(l: &Language, code: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(c) = code[at..].chars().next() {
        let text = &code[at..];
        let before = code[..at].chars().next_back();
        let (kind, long) = if text.starts_with(l.comment) && before.is_none_or(char::is_whitespace) {
            ("comment", length(text, |c| c != '\n'))
        } else if l.quotes.contains(c) {
            ("string", quoted(text, c))
        } else if Some(c) == l.atom_quote {
            ("atom", quoted(text, c))
        } else if c.is_ascii_digit() {
            ("number", number(text))
        } else if is_word(c) {
            let end = length(text, is_word);
            let word = if l.any_case { text[..end].to_lowercase() } else { text[..end].to_string() };
            (if l.keywords.split_whitespace().any(|w| w == word) { "keyword" } else { "" }, end)
        } else {
            ("", c.len_utf8())
        };
        if kind.is_empty() {
            out += &escape(&text[..long]);
        } else {
            span(&mut out, kind, &text[..long]);
        }
        at += long;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The colours alone: `[kind text]`.
    fn seen(name: &str, code: &str) -> String {
        highlight(name, code).replace("<span class=\"t-", "[").replace("\">", " ").replace("</span>", "]").replace("&quot;", "'")
    }

    #[test]
    fn colours_potion() {
        assert_eq!(seen("potion", "const x: int = 1..9;"), "[keyword const] x: [type int] = [number 1]..[number 9];");
        assert_eq!(seen("potion", "Ok(#none) // why"), "[type Ok]([atom #none]) [comment // why]");
        assert_eq!(seen("potion", "m.type"), "m.type");
    }

    #[test]
    fn colours_the_code_inside_a_string() {
        assert_eq!(seen("potion", r#""a ${f({b: 1})} c";"#), "[string 'a ][hole ${]f({b: [number 1]})[hole }][string  c'];");
        assert_eq!(seen("potion", "\"${x\"\ny"), "[string '][hole ${]x[string ']\ny");
    }

    #[test]
    fn keeps_every_character() {
        for code in ["\"\"\"\n é ${a} \\\" \"\"\" x", "\"open", "sql\"select ${x}\n from t\"", "r\"\\d+\"i", "#", "@", "\\"] {
            let html = highlight("potion", code);
            let mut text = String::new();
            let mut tag = false;
            for c in html.chars() {
                match c {
                    '<' => tag = true,
                    '>' => tag = false,
                    _ if !tag => text.push(c),
                    _ => {}
                }
            }
            assert_eq!(text.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"), code);
        }
    }
}
