//! Offline composer. Text is converted only on an explicit Tab.
use std::{
    fs,
    io::{self, IsTerminal, Read, Write},
    path::Path,
    process::{Command, Stdio},
};
const VOCAB: &str = include_str!("words.txt");
const LETTERS: &str = "ابتټثجځچڅحخدډذرړزژږسشښصضطظعغفقکګلمنوهۀيېیۍئآے";
pub fn vocabulary() -> impl Iterator<Item = (&'static str, &'static str)> {
    VOCAB
        .lines()
        .filter_map(|line| line.split_once(' '))
        .chain(jaba_catalog::ENTRIES.iter().map(|e| (e.roman, e.name)))
}
struct Terminal(Option<String>);
fn stty(flags: &[&str]) -> io::Result<String> {
    let r = Command::new("stty")
        .args(flags)
        .stdin(Stdio::inherit())
        .output()?;
    if !r.status.success() {
        return Err(io::Error::other("stty"));
    }
    Ok(String::from_utf8_lossy(&r.stdout).trim().to_owned())
}
impl Drop for Terminal {
    fn drop(&mut self) {
        if let Some(s) = &self.0 {
            let _ = stty(&[s]);
            print!("\x1b[?2004l");
            let _ = io::stdout().flush();
        }
    }
}
fn choices(word: &str, source: &str, indent: usize) -> Vec<String> {
    let mut out = vec![];
    for (roman, pashto) in vocabulary() {
        if word.eq_ignore_ascii_case(roman) && !out.iter().any(|s| s == pashto) {
            out.push(pashto.to_string())
        }
    }
    if let Some(c) = word
        .strip_prefix("letter")
        .and_then(|i| i.parse::<usize>().ok())
        .and_then(|i| LETTERS.chars().nth(i))
    {
        out.push(c.to_string())
    }
    if word.starts_with("digits") && word.len() > 6 && word[6..].bytes().all(|b| b.is_ascii_digit())
    {
        out.push(
            word[6..]
                .bytes()
                .map(|b| char::from_u32(0x6f0 + u32::from(b - b'0')).unwrap())
                .collect(),
        );
    }
    // Walk outward from the current indentation. Ignore closed blocks,
    // comments and quoted strings when collecting name completions.
    if !word.is_empty() {
        let mut depth = indent;
        'lines: for row in source.lines().rev() {
            let text = row.trim_start();
            let spaces = row.len() - text.len();
            if text.is_empty() || text.starts_with('#') || spaces > depth {
                continue;
            }
            depth = spaces;
            let Ok((tokens, _)) = jaba_source::scan(text) else {
                continue;
            };
            for t in tokens {
                let n = t.s.as_str();
                if n != word
                    && n.starts_with(word)
                    && jaba_source::ident(n)
                    && !out.iter().any(|s| s == n)
                {
                    out.push(n.into());
                    if out.len() >= 9 {
                        break 'lines;
                    }
                }
            }
        }
    }
    out
}
fn tokens(source: &str) {
    match jaba_source::scan(source) {
        Ok((items, _)) => {
            let (mut at, mut line, mut col) = (0, 1, 1);
            for t in items {
                for ch in source[at..t.p].chars() {
                    if ch == '\n' {
                        line += 1;
                        col = 1
                    } else if ch != '\u{feff}' {
                        col += 1
                    }
                }
                at = t.p;
                let hint = VOCAB
                    .lines()
                    .filter_map(|s| s.split_once(' '))
                    .find(|(_, value)| *value == t.s)
                    .map_or("", |(roman, _)| roman);
                let kind = if t.s.starts_with(['"', '\'']) {
                    "literal"
                } else if jaba_source::ident(&t.s) {
                    "word"
                } else if t.s.starts_with(|c: char| c.is_ascii_digit()) {
                    "number"
                } else {
                    "symbol"
                };
                println!("{line}:{col} {kind} {} {hint}", t.s.escape_default());
            }
        }
        Err(errors) => {
            for e in errors {
                println!("{}", e.render("-", source, "expert"))
            }
        }
    }
}
fn previous_word(s: &str) -> usize {
    s.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_')
        .len()
}
fn visible(s: &str) -> String {
    s.chars()
        .map(|x| {
            if x.is_control() && x != '\n' || jaba_source::bidi(x) {
                '�'
            } else {
                x
            }
        })
        .collect()
}
pub fn session(path: &Path) -> io::Result<()> {
    let original = match path.symlink_metadata() {
        Ok(m) if m.is_file() && m.len() <= 4194304 => Some(fs::read_to_string(path)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        _ => return Err(io::Error::other("ناسم فايل")),
    };
    let mut source = original.clone().unwrap_or_default();
    // stty and byte-at-a-time editing require a Unix terminal. Other
    // consoles can still submit complete lines through the same parser.
    let live = cfg!(unix) && io::stdin().is_terminal();
    let _terminal = if live {
        let old = stty(&["-g"])?;
        stty(&["-icanon", "-echo", "-isig", "min", "1", "time", "0"])?;
        print!("\x1b[?2004h");
        Terminal(Some(old))
    } else {
        Terminal(None)
    };
    println!(
        "Tab → پښتو | Esc → لغوه | Ctrl-Z → واپس\n:letters  :tokens  :undo  :preview  :save  :quit"
    );
    if original.is_some() {
        println!("{}", visible(&source))
    }
    let mut line = String::new();
    let mut right = String::new();
    let mut before = None;
    let mut pasted = false;
    let mut menu: Vec<String> = Vec::new();
    let mut bytes = io::stdin().lock().bytes();
    let mut save = false;
    let mut paste = false;
    let mut after_cr = false;
    loop {
        if live {
            print!(
                "\r\x1b[2K> {}\x1b[s{}\x1b[u",
                visible(&line),
                visible(&right)
            );
            io::stdout().flush()?
        }
        let Some(b) = bytes.next() else { return Ok(()) };
        let b = b?;
        // A CRLF pair is one Enter. Counting both bytes would insert a
        // blank line and consume the confirmation directly after :save.
        if !live {
            let trailing_lf = after_cr && b == b'\n';
            after_cr = b == b'\r';
            if trailing_lf {
                continue;
            }
        }
        if b == 27 {
            let mut buf = String::new();
            menu.clear();
            if live {
                stty(&["min", "0", "time", "1"])?;

                for _ in 0..6 {
                    let Some(Ok(c)) = bytes.next() else { break };
                    buf.push(c as char);
                    if buf.len() == 1 && c != b'[' {
                        line.push(c as char);
                        break;
                    }
                    if c == b'~' || c.is_ascii_alphabetic() {
                        break;
                    }
                }
                stty(&["min", "1", "time", "0"])?;
            }
            match buf.as_str() {
                "[200~" => {
                    paste = true;
                    pasted = true
                }
                "[201~" => paste = false,
                "[D" if !paste => {
                    if let Some(c) = line.pop() {
                        right.insert(0, c)
                    }
                }
                "[C" if !paste && !right.is_empty() => line.push(right.remove(0)),
                "" if !paste => {
                    if let Some(old) = before.take() {
                        line = old
                    }
                }
                _ => {}
            }
            before = None;
            continue;
        }
        if paste {
            if b >= 32 || matches!(b, b'\n' | b'\t') {
                line.push(read_char(b, &mut bytes)?)
            }
        } else if !menu.is_empty() && matches!(b, b'1'..=b'9') {
            if let Some(s) = menu.get((b - b'1') as usize) {
                before = Some(line.clone());
                line.truncate(previous_word(&line));
                line.push_str(s)
            }
            menu.clear()
        } else {
            match b {
                3 | 4 => return Ok(()),
                8 | 127 => {
                    line.pop();
                    before = None;
                    menu.clear()
                }
                26 => {
                    if let Some(s) = before.take() {
                        line = s
                    }
                }
                21 => {
                    line.clear();
                    right.clear();
                    pasted = false;
                    menu.clear();
                    before = None
                }
                9 => {
                    let j = previous_word(&line);
                    menu = choices(&line[j..], &source, line.len() - line.trim_start().len());
                    if menu.len() == 1 {
                        before = Some(line.clone());
                        line.truncate(j);
                        line.push_str(&menu[0]);
                        menu.clear()
                    } else if !menu.is_empty() {
                        println!();
                        for (i, v) in menu.iter().enumerate() {
                            println!("{} {v}", i + 1)
                        }
                    }
                }
                10 | 13 => {
                    line.push_str(&right);
                    right.clear();
                    if live {
                        println!()
                    }
                    if save {
                        if !pasted && (line == "yes" || line == "هو") {
                            let dir = path
                                .parent()
                                .filter(|d| !d.as_os_str().is_empty())
                                .unwrap_or(Path::new("."));
                            let mut temp = tempfile::NamedTempFile::new_in(dir)?;
                            temp.write_all(source.as_bytes())?;
                            if let Some(contents) = &original {
                                if !path.symlink_metadata()?.is_file()
                                    || *contents != fs::read_to_string(path)?
                                {
                                    return Err(io::Error::other("فايل بدل شوے دے"));
                                }
                                temp.persist(path).map_err(|e| e.error)?;
                            } else {
                                temp.persist_noclobber(path).map_err(|e| e.error)?;
                            }
                            return Ok(());
                        }
                        save = false;
                    } else {
                        match if pasted { "" } else { line.as_str() } {
                            ":tokens" => tokens(&source),
                            ":quit" => return Ok(()),
                            ":letters" => {
                                for (i, c) in LETTERS.chars().enumerate() {
                                    print!("letter{i} {c}  ")
                                }
                                println!()
                            }
                            ":preview" | ":save" => {
                                println!("{}", visible(&source));
                                if line == ":save" {
                                    println!("خوندي کول؟ هو / yes");
                                    save = true
                                }
                            }
                            ":undo" => source.truncate(
                                source
                                    .trim_end_matches('\n')
                                    .rfind('\n')
                                    .map_or(0, |n| n + 1),
                            ),
                            _ => {
                                if !source.is_empty() && !source.ends_with('\n') {
                                    source.push('\n')
                                }
                                source.push_str(&line);
                                source.push('\n')
                            }
                        }
                    }
                    before = None;
                    pasted = false;
                    line.clear();
                    menu.clear()
                }
                32..=255 => {
                    line.push(read_char(b, &mut bytes)?);
                    before = None;
                    menu.clear()
                }
                _ => {}
            }
        }
        if line.len() + right.len() + source.len() > 4194304 {
            return Err(io::Error::other("4 MiB"));
        }
    }
}
fn read_char(b: u8, iter: &mut impl Iterator<Item = io::Result<u8>>) -> io::Result<char> {
    let mut buf = vec![b];
    while buf.len() <= 4 {
        if let Ok(s) = std::str::from_utf8(&buf) {
            return Ok(s.chars().next().unwrap());
        }
        if buf.len() == 4 {
            break;
        }
        buf.push(iter.next().ok_or_else(|| io::Error::other("UTF-8"))??)
    }
    Err(io::Error::other("UTF-8"))
}
/// Short offline glosses shared by compatible editor clients.
pub fn gloss(word: &str) -> Option<&'static str> {
    static GLOSSES: std::sync::OnceLock<std::collections::BTreeMap<&str, &str>> =
        std::sync::OnceLock::new();
    GLOSSES
        .get_or_init(|| {
            include_str!("glosses.txt")
                .lines()
                .filter_map(|s| s.split_once(' '))
                .collect()
        })
        .get(word)
        .copied()
}

/// An editor example can be a line from a larger block, not a complete program.
pub fn example(word: &str) -> Option<&'static str> {
    static EXAMPLES: std::sync::OnceLock<std::collections::BTreeMap<&str, &str>> =
        std::sync::OnceLock::new();
    EXAMPLES
        .get_or_init(|| {
            include_str!("examples.txt")
                .lines()
                .filter_map(|s| s.split_once(' '))
                .collect()
        })
        .get(word)
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dictionary_examples() {
        for line in VOCAB.lines() {
            let (_, word) = line.split_once(' ').unwrap();
            let code = example(word).unwrap();
            assert!(code.contains(word), "{line}");
            assert!(jaba_source::scan(code).is_ok(), "{code}");
        }
    }
    #[test]
    fn hints() {
        assert_eq!(
            choices("abc", "abc1 = 1\nکه سم نو\n    abc2 = 2\n# abc3", 0),
            ["abc1"]
        );
        assert_eq!(choices("walika", "", 0), ["وليکه"]);
        assert_eq!(choices("Kar_oka", "", 0), ["کار_وکړه"]);
        assert_eq!(choices("نو", "نوم نور", 0), ["نوم", "نور"]);
    }
}
