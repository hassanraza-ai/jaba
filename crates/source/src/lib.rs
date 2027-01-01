//! Source locations refer to original UTF-8 bytes, including on CRLF input.
use serde_json::json;
use unicode_normalization::UnicodeNormalization;
pub fn canonical(s: &str) -> String {
    s.nfc().collect()
}
pub fn ident(s: &str) -> bool {
    let mut c = s.chars();
    c.next()
        .is_some_and(|x| x == '_' || unicode_ident::is_xid_start(x))
        && c.all(unicode_ident::is_xid_continue)
}
pub fn loc(src: &str, p: usize) -> (usize, usize) {
    let s = &src[..src.floor_char_boundary_compat(p)];
    (
        s.matches('\n').count() + 1,
        s.rsplit('\n')
            .next()
            .unwrap_or("")
            .trim_start_matches('\u{feff}')
            .chars()
            .count()
            + 1,
    )
}
trait Boundary {
    fn floor_char_boundary_compat(&self, p: usize) -> usize;
}
impl Boundary for str {
    fn floor_char_boundary_compat(&self, p: usize) -> usize {
        let mut n = p.min(self.len());
        while !self.is_char_boundary(n) {
            n -= 1
        }
        n
    }
}
#[derive(Debug, Clone)]
pub struct Error {
    pub p: usize,
    pub code: u16,
    pub msg: String,
    pub hint: String,
    pub related: Option<usize>,
    pub later_use: Option<usize>,
    pub warning: bool,
}
pub type Res<T> = Result<T, Error>;
pub fn err(p: usize, code: u16, msg: impl Into<String>) -> Error {
    Error {
        p,
        code,
        msg: msg.into(),
        hint: String::new(),
        related: None,
        later_use: None,
        warning: false,
    }
}
/// Return the exclusive byte boundary for a diagnostic, preserving the
/// original spelling of an identifier, quoted literal or decimal number.
pub fn token_end(src: &str, start: usize) -> usize {
    let Some(tail) = src.get(start..) else {
        return src.len();
    };
    let Some(first) = tail.chars().next() else {
        return start;
    };
    if matches!(first, '"' | '\'') {
        let mut escaped = false;
        for (i, c) in tail.char_indices().skip(1) {
            if matches!(c, '\r' | '\n') {
                return start + i;
            }
            if c == first && !escaped {
                return start + i + 1;
            }
            escaped = !escaped && c == '\\';
        }
        return src.len();
    }
    if digit(first).is_some() {
        let mut digits = tail.char_indices().peekable();
        let mut decimal = false;
        while let Some((i, c)) = digits.next() {
            if digit(c).is_some() {
                continue;
            }
            if !decimal && c == '.' && digits.peek().is_some_and(|(_, c)| digit(*c).is_some()) {
                decimal = true;
            } else {
                return start + i;
            }
        }
        return src.len();
    }
    start
        + tail
            .chars()
            .take_while(|c| unicode_ident::is_xid_continue(*c))
            .map(char::len_utf8)
            .sum::<usize>()
            .max(first.len_utf8())
}
impl Error {
    pub fn hint(mut self, s: impl Into<String>) -> Self {
        self.hint = s.into();
        self
    }
    pub fn related(mut self, p: usize) -> Self {
        self.related = Some(p);
        self
    }
    pub fn later_use(mut self, p: usize) -> Self {
        self.later_use = Some(p);
        self
    }
    pub fn warn(mut self) -> Self {
        self.warning = true;
        self
    }
    pub fn render(&self, path: &str, src: &str, mode: &str) -> String {
        let p = src.floor_char_boundary_compat(self.p);
        let (l, c) = loc(src, p);
        let tail = &src[p..];
        let len = token_end(src, p) - p;
        let token = &tail[..len];
        let code = format!("J{:04}", self.code);
        let label = if self.warning {
            "خبردارے"
        } else {
            "غلطي"
        };
        let related = self.related.map(|q| loc(src, q));
        if mode == "machine" {
            return json!({"schema":1,"code":code,"severity":if self.warning{"warning"}else{"error"},"message":self.msg,"path":path,"start":self.p,"end":self.p+len,"line":l,"column":c,"related":related,"suggestions":if self.hint.is_empty(){vec![]}else{vec![&self.hint]}}).to_string();
        }
        let path = visible(path);
        let mut s = format!("{path}:{l}:{c} {code} {label} — {}", self.msg);
        if mode != "expert" {
            for line in [related.map(|x| x.0).filter(|line| *line != l), Some(l)]
                .into_iter()
                .flatten()
            {
                if let Some(row) = src.lines().nth(line - 1) {
                    s += &format!("\n {line:>4} | {}", visible(row));
                }
            }
            if !token.trim().is_empty() {
                s += &format!(
                    "\n      | {}^ «{}»",
                    " ".repeat(c.saturating_sub(1).min(256)),
                    visible(token)
                )
            }
            if let Some((a, b)) = related {
                s += &format!("\nاړوند ځای — {path}:{a}:{b}")
            }
            if !self.hint.is_empty() {
                s += &format!("\nمرسته — {}", self.hint)
            }
            if self.code == 1001 && related.is_some() {
                if let Some((_, after)) = self.hint.split_once('«') {
                    if let Some((name, _)) = after.split_once('»') {
                        let start = src[..p].rfind('\n').map_or(0, |n| n + 1);
                        let end = src[p..].find('\n').map_or(src.len(), |n| n + p);
                        s += &format!(
                            "\n {l:>4} | {}{name}{}",
                            visible(&src[start..p]),
                            visible(src[p + len..end].trim_end_matches('\r'))
                        );
                    }
                }
            }
            if mode == "beginner" {
                s += &format!(
                    "\nلومړی کرښه {l}، ځای {c} وګوره. د سمولو نه پس بیا وګوره.\n{}",
                    match self.code {
                        6 => "د يوې شمېرې ټولې هندسې په يو ډول وليکه. د شمېرې قيمت مه بدلوه.",
                        2003 =>
                            "وګوره چې دلته کوم قسم پکار دے او تا کوم قسم ورکړے دے. «۲» او «\"۲\"» بېل قسمونه دي.",
                        2008 => "کار_وکړه وښيه(نوم: ليک)\n    وليکه(نوم)\nوښيه(نوم = \"حسن\")",
                        2030 =>
                            "د هرې پاتې برخې دپاره په «وګوره» کښې يوه څانګه زياته کړه. که شرط لرې، بې شرطه څانګه ورپسې وليکه.",
                        2034 =>
                            "وګوره شمېره_ولوله(\"۲\")\n    کامياب(n)\n        وليکه(n)\n    غلطي(e)\n        وليکه(e)",
                        0..=999 => "که سم نو\n    وليکه(\"سلام\")",
                        1000..=1999 => "نوم = \"حسن\"\nوليکه(نوم)",
                        2000..=2999 => "بدلېدونکی عمر = 25\nعمر = 26",
                        3000..=3999 => "نوم = \"حسن\"\nوليکه(نوم)\nبل = نوم",
                        _ => "د ژبې لارښود وګوره.",
                    }
                )
            }
        }
        s
    }
}
pub fn bidi(x: char) -> bool {
    matches!(x,'\u{061c}'|'\u{200e}'|'\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
}
fn visible(s: &str) -> String {
    s.chars()
        .flat_map(|x| {
            if bidi(x) || x.is_control() {
                x.escape_default().to_string()
            } else {
                x.to_string()
            }
            .chars()
            .collect::<Vec<_>>()
        })
        .collect()
}
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub p: usize,
    pub s: String,
    pub doc: String,
}
pub fn scan(src: &str) -> Result<(Vec<Token>, Vec<Error>), Vec<Error>> {
    scan_inner(src, false)
}
/// Editor-only tokenization for unfinished calls. Never used to accept a program.
pub fn scan_incomplete(src: &str) -> Result<Vec<Token>, Vec<Error>> {
    scan_inner(src, true).map(|(tokens, _)| tokens)
}
fn scan_inner(src: &str, incomplete: bool) -> Result<(Vec<Token>, Vec<Error>), Vec<Error>> {
    let mut out = vec![];
    let mut ds = vec![];
    let mut warnings = vec![];
    let mut doc_indent = 0;
    let mut stack = vec![];
    let mut depth = 0;
    let mut doc = String::new();
    let mut base = 0;
    for row in src.split_inclusive('\n') {
        let line = row
            .strip_suffix("\r\n")
            .or_else(|| row.strip_suffix('\n'))
            .unwrap_or(row);
        let first = if base == 0 && line.starts_with('\u{feff}') {
            3
        } else {
            0
        };
        let mut i = first;
        let at = base;
        base += row.len();
        if ds.len() >= 20 {
            break;
        }
        if let Some(p) = line.find('\r') {
            ds.push(err(at + p, 1, "ناسمه کرښه"))
        }
        while line[i..].starts_with([' ', '\t']) {
            if line[i..].starts_with('\t') && stack.is_empty() {
                ds.push(err(at + i, 2, "ټب مه کاروه").hint("څلور خالي ځايونه ورکړه"));
                break;
            }
            i += 1
        }
        if i == line.len() {
            doc.clear();
            continue;
        }
        if doc_indent != i - first {
            doc.clear()
        }
        doc_indent = i - first;
        let mut count = out.len();
        let mut push = |p: usize, s: &str, d: String| {
            out.push(Token {
                p: at + p,
                s: s.into(),
                doc: d,
            })
        };
        if !line[i..].starts_with('#') && stack.is_empty() {
            let n = (i - first) / 4;
            if (i - first) % 4 != 0 || n > depth + 1 || n > 256 {
                ds.push(err(at + i, 3, "د کرښې واټن سم نه دے").hint(format!(
                    "{} يا {} خالي ځايونه",
                    depth * 4,
                    (depth + 1) * 4
                )));
                continue;
            }
            if n > depth {
                push(i, "<in>", String::new())
            }
            for _ in n..depth {
                push(i, "<out>", String::new())
            }
            depth = n;
        }
        let mut any = false;
        while i < line.len() && ds.len() < 20 {
            let x = line[i..].chars().next().unwrap();
            let start = i;
            i += x.len_utf8();
            if matches!(x, ' ' | '\t') {
                continue;
            }
            if x == '#' {
                if !any && line[i..].starts_with('#') {
                    doc += line[i + 1..].trim();
                    doc.push('\n')
                }
                for (j, y) in line[start..]
                    .char_indices()
                    .filter(|(_, y)| bidi(*y))
                    .take(20)
                {
                    if warnings.len() < 21 {
                        warnings.push(
                            err(at + start + j, 4, format!("پټ نښان U+{:04X}", y as u32)).warn(),
                        )
                    }
                }
                break;
            }
            any = true;
            let s = if x == '"' || x == '\'' {
                let mut closed = false;
                let mut escape = false;
                for y in line[i..].chars() {
                    if bidi(y) && warnings.len() < 21 {
                        warnings.push(err(at + i, 4, format!("پټ نښان U+{:04X}", y as u32)).warn())
                    }
                    i += y.len_utf8();
                    if escape {
                        escape = false
                    } else if y == '\\' {
                        escape = true
                    } else if y == x {
                        closed = true;
                        break;
                    }
                }
                if !closed {
                    ds.push(
                        err(at + start, 5, "د ليک نښه پوره نه ده")
                            .hint(format!("په اخر کښې {x} وليکه")),
                    );
                    break;
                }
                line[start..i].into()
            } else if let Some((family, d)) = digit(x) {
                let mut s = d.to_string();
                let mut fractional = false;
                let prior = ds.len();
                for y in line[i..].chars() {
                    if y == '.'
                        && !fractional
                        && line[i + 1..].chars().next().and_then(digit).is_some()
                    {
                        fractional = true;
                        s.push('.');
                        i += 1;
                        continue;
                    }
                    if let Some((other, d)) = digit(y) {
                        if family != other && ds.len() < 20 {
                            ds.push(err(at + i, 6, "شمېرې په يو ډول وليکه"))
                        }
                        s.push(d);
                        i += y.len_utf8()
                    } else {
                        break;
                    }
                }
                if ds.len() > prior {
                    // A suggestion covers the whole literal. Preserve its digits,
                    // leading zeros and decimal point. Bound repeated output.
                    let hint = if s.len() <= 48 {
                        let local: String = s
                            .chars()
                            .map(|c| match c {
                                '0'..='9' => char::from_u32('۰' as u32 + c as u32 - '0' as u32)
                                    .expect("Pashto digit"),
                                _ => c,
                            })
                            .collect();
                        format!("ټوله شمېره داسې وليکه — {s} يا {local}")
                    } else {
                        "په ټوله شمېره کښې يو ډول هندسې وکاروه".into()
                    };
                    for error in &mut ds[prior..] {
                        error.hint.clone_from(&hint);
                    }
                }
                s
            } else if unicode_ident::is_xid_start(x) || x == '_' {
                for y in line[i..].chars() {
                    if !unicode_ident::is_xid_continue(y) || bidi(y) {
                        break;
                    }
                    i += y.len_utf8()
                }
                let name = &line[start..i];
                if name.contains(|y: char| y.is_ascii_alphabetic())
                    && name.contains(|y: char| matches!(y, '\u{0600}'..='\u{06ff}'))
                    && warnings.len() < 21
                {
                    warnings.push(err(at + start, 7, "په نوم کښې دوه رسم الخطونه دي").warn())
                }
                canonical(name)
            } else {
                if x == '(' || x == '[' {
                    stack.push((x, at + start));
                    if stack.len() > 256 {
                        return Err(vec![err(at + start, 8, "ډېر ژور عبارت")]);
                    }
                } else if x == ')' || x == ']' {
                    if !matches!(
                        (stack.pop(), x),
                        (Some(('(', _)), ')') | (Some(('[', _)), ']')
                    ) {
                        ds.push(err(at + start, 9, "قوس سم نه دے"))
                    }
                } else if !",،.:+-*/%=<>!".contains(x) {
                    ds.push(err(at + start, 10, format!("ناسم نښان U+{:04X}", x as u32)));
                    continue;
                }
                if ["**", ">=", "<=", "==", "!=", "->"]
                    .iter()
                    .any(|op| line[start..].starts_with(op))
                {
                    i += 1
                }
                if x == '،' {
                    ",".into()
                } else {
                    line[start..i].into()
                }
            };
            push(start, &s, std::mem::take(&mut doc));
            count += 1;
            if count > 500_000 {
                return Err(vec![err(at + i, 8, "ډېر اوږد عبارت")]);
            }
        }
        if any && stack.is_empty() {
            out.push(Token {
                p: at + line.len(),
                s: "<nl>".into(),
                doc: String::new(),
            })
        }
    }
    if !incomplete && let Some((_, p)) = stack.first() {
        ds.push(err(*p, 11, "قوس بند کړه"))
    }
    for _ in 0..depth {
        out.push(Token {
            p: src.len(),
            s: "<out>".into(),
            doc: String::new(),
        })
    }
    out.push(Token {
        p: src.len(),
        s: "<end>".into(),
        doc: String::new(),
    });
    if !ds.is_empty() {
        if ds.len() >= 20 {
            ds.push(err(src.len(), 12, "ډېرې غلطۍ"))
        }
        Err(ds)
    } else {
        if warnings.len() > 20 {
            warnings[20] = err(src.len(), 12, "نور خبرداري هم شته").warn()
        }
        Ok((out, warnings))
    }
}
fn digit(c: char) -> Option<(u32, char)> {
    [48, 0x660, 0x6f0].into_iter().find_map(|b| {
        let d = (c as u32).wrapping_sub(b);
        char::from_digit(d, 10).map(|v| (b, v))
    })
}
pub fn formatted(src: &str, tokens: &[Token]) -> std::io::Result<String> {
    let mut out = String::new();
    let mut cursor = 0;
    for t in tokens {
        // Only touch the horizontal gaps adjacent to known operators. The
        // original UTF-8 spelling survives digit and identifier normalization.
        let (before, after) = match t.s.as_str() {
            "=" | "==" | "!=" | ">=" | "<=" | ">" | "<" | "+" | "*" | "/" | "%" | "**" | "->" => {
                (true, true)
            }
            "," | ":" => (false, true),
            _ => continue,
        };
        let end = t.p
            + if src[t.p..].starts_with('،') {
                2
            } else {
                t.s.len()
            };
        let left = &src[cursor..t.p];
        if before && !left.trim_end_matches(' ').ends_with('\n') && !left.trim().is_empty() {
            out.push_str(left.trim_end_matches(' '));
            out.push(' ');
        } else {
            out.push_str(left)
        }
        out.push_str(&src[t.p..end]);
        let right = src[end..].trim_start_matches(' ');
        if after && !right.is_empty() && !right.starts_with(['\r', '\n', ')', ']']) {
            out.push(' ')
        }
        cursor = src.len() - right.len();
    }
    out.push_str(&src[cursor..]);
    let newline = if src.contains("\r\n") { "\r\n" } else { "\n" };
    let mut text = String::new();
    for line in out.lines() {
        text.push_str(line.trim_end_matches([' ', '\t']));
        text.push_str(newline);
    }
    let same = scan(&text).is_ok_and(|(ts, _)| {
        ts.len() == tokens.len()
            && ts
                .iter()
                .zip(tokens)
                .all(|(a, b)| a.s == b.s && a.doc == b.doc)
    });
    if !same {
        return Err(std::io::Error::other(
            "J6100 د عبارت معنا بدلېږي، فايل پاتې شو",
        ));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout() {
        let a = "## doc\nکه عمر >= ١٨ نو\n    وليکه(نوم، ۲)\n";
        let b = a.replace('\n', "\r\n");
        let tokens = |s: &str| {
            scan(s)
                .unwrap()
                .0
                .into_iter()
                .map(|x| x.s)
                .collect::<Vec<_>>()
        };
        assert_eq!(tokens(a), tokens(&b));
        assert_eq!(
            tokens(a),
            [
                "که",
                "عمر",
                ">=",
                "18",
                "نو",
                "<nl>",
                "<in>",
                "وليکه",
                "(",
                "نوم",
                ",",
                "2",
                ")",
                "<nl>",
                "<out>",
                "<end>"
            ]
        );
        assert_eq!(scan(a).unwrap().0[0].doc, "doc\n");
    }
    #[test]
    fn canonical_names_preserve_source_and_literal_spelling() {
        let value = "e\u{301} ب\u{650} 👩\u{200d}💻 ک\u{200c}ت 1۲٣";
        let source = format!("## {value}\ne\u{301}=\"{value}\" # {value}\nوليکه(é)\n");
        let (tokens, _) = scan(&source).unwrap();
        assert_eq!(tokens[0].s, "é");
        assert_eq!(tokens[0].doc, format!("{value}\n"));
        assert_eq!(tokens[2].s, format!("\"{value}\""));
        assert_eq!(
            formatted(&source, &tokens).unwrap(),
            source.replace('=', " = ")
        );
        assert_ne!(canonical("ی"), canonical("ي"));
        assert_eq!(scan("۱۲3").unwrap_err()[0].code, 6);
    }
    #[test]
    fn reject() {
        for s in [
            "\tX",
            "1۸",
            "a\u{202e}",
            "\"",
            ";",
            "a\n      b",
            "(",
            "#\rX",
        ] {
            assert!(scan(s).is_err(), "{s}")
        }
    }
    #[test]
    fn literal_ranges() {
        for literal in [r#""a\"👋""#, "'ب'", "۳.۵", "e\u{301}", "1"] {
            let src = format!("نوم = {literal}، ۱");
            let p = "نوم = ".len();
            assert_eq!(&src[p..token_end(&src, p)], literal);
        }
        let open = "\"ب\r\nnext";
        assert_eq!(token_end(open, 0), "\"ب".len());
        assert_eq!(token_end("", 0), 0);
    }
    #[test]
    fn span() {
        let s = "x\nوليکه(نام)";
        let p = s.find("نام").unwrap();
        assert_eq!(loc(s, p), (2, 7));
        let j: serde_json::Value =
            serde_json::from_str(&err(p, 1001, "نوم").render("s", s, "machine")).unwrap();
        assert_eq!(j["end"], s.len() - 1)
    }
}
