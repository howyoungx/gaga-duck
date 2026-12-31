//! JSON, read small and strictly: what comes in here has been written by anybody. Nothing calls itself (how deep it goes is counted),
//! and whatever is not quite right is nothing at all: no number that is none, no name twice, no comma too many, nothing behind the end.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}

/// How long it may be, how deep things may lie in each other, and how many values there may be in all.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub bytes: usize,
    pub deep: u8,
    pub items: usize,
}

impl Json {
    /// What stands under this name, if this has names.
    pub fn get(&self, name: &str) -> Option<&Json> {
        match self {
            Json::Map(all) => all.iter().find(|q| q.0 == name).map(|q| &q.1),
            _ => None,
        }
    }
    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(t) => Some(t),
            _ => None,
        }
    }
    pub fn num(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn list(&self) -> Option<&[Json]> {
        match self {
            Json::List(all) => Some(all),
            _ => None,
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    i: usize,
}

impl Reader<'_> {
    fn now(&self) -> u8 {
        self.text.as_bytes().get(self.i).copied().unwrap_or(0)
    }
    fn blanks(&mut self) {
        while matches!(self.now(), b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn takes(&mut self, what: &str) -> Option<()> {
        self.text.as_bytes()[self.i..].starts_with(what.as_bytes()).then(|| self.i += what.len())
    }
    fn digits(&mut self) -> usize {
        let from = self.i;
        while self.now().is_ascii_digit() {
            self.i += 1;
        }
        self.i - from
    }
    fn number(&mut self) -> Option<f64> {
        let from = self.i;
        self.takes("-");
        let zero = self.now() == b'0';
        let n = self.digits();
        if n == 0 || zero && n > 1 || self.takes(".").is_some() && self.digits() == 0 {
            return None;
        }
        if matches!(self.now(), b'e' | b'E') {
            self.i += 1;
            if matches!(self.now(), b'+' | b'-') {
                self.i += 1;
            }
            if self.digits() == 0 {
                return None;
            }
        }
        self.text[from..self.i].parse().ok().filter(|n: &f64| n.is_finite())
    }
    fn hex(&mut self) -> Option<u32> {
        let four = self.text.as_bytes().get(self.i..self.i + 4)?;
        self.i += 4;
        four.iter().try_fold(0, |n, c| Some(n * 16 + (*c as char).to_digit(16)?))
    }
    fn string(&mut self) -> Option<String> {
        self.takes("\"")?;
        let mut o = String::new();
        loop {
            let from = self.i;
            while !matches!(self.now(), b'"' | b'\\' | 0..=31) {
                self.i += 1;
            }
            o.push_str(&self.text[from..self.i]);
            let c = self.now();
            self.i += 1;
            match c {
                b'"' => return Some(o),
                b'\\' => {}
                _ => return None,
            }
            let c = self.now();
            self.i += 1;
            o.push(match c {
                b'"' | b'\\' | b'/' => c as char,
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'u' => {
                    let mut n = self.hex()?;
                    if (0xD800..0xDC00).contains(&n) {
                        self.takes("\\u")?;
                        let low = self.hex().filter(|l| (0xDC00..0xE000).contains(l))?;
                        n = 0x10000 + ((n - 0xD800) << 10) + (low - 0xDC00);
                    }
                    char::from_u32(n)?
                }
                _ => return None,
            });
        }
    }
    /// The name of what comes next in a map, and the colon.
    fn name(&mut self) -> Option<String> {
        self.blanks();
        let name = self.string()?;
        self.blanks();
        self.takes(":")?;
        Some(name)
    }
}

/// One value, and nothing else.
pub fn read(text: &str, l: Limits) -> Option<Json> {
    if text.len() > l.bytes {
        return None;
    }
    let mut r = Reader { text, i: 0 };
    // What is still open, and under which name the next value goes in there.
    let mut open: Vec<(Json, String)> = Vec::new();
    let mut items = 0;
    loop {
        r.blanks();
        items += 1;
        if items > l.items {
            return None;
        }
        let mut done = match r.now() {
            c @ (b'{' | b'[') => {
                if open.len() >= l.deep as usize {
                    return None;
                }
                r.i += 1;
                r.blanks();
                let map = c == b'{';
                let new = if map { Json::Map(Vec::new()) } else { Json::List(Vec::new()) };
                if r.now() != c + 2 {
                    let name = if map { r.name()? } else { String::new() };
                    open.push((new, name));
                    continue;
                }
                r.i += 1;
                new
            }
            b'"' => Json::Text(r.string()?),
            b't' => r.takes("true").map(|_| Json::Bool(true))?,
            b'f' => r.takes("false").map(|_| Json::Bool(false))?,
            b'n' => r.takes("null").map(|_| Json::Null)?,
            _ => Json::Num(r.number()?),
        };
        // It goes where it belongs; and whatever ends with it, too.
        loop {
            r.blanks();
            let Some((to, name)) = open.last_mut() else { return (r.i == text.len()).then_some(done) };
            let end = match to {
                Json::Map(all) => {
                    if all.iter().any(|q| q.0 == *name) {
                        return None;
                    }
                    all.push((std::mem::take(name), done));
                    b'}'
                }
                Json::List(all) => {
                    all.push(done);
                    b']'
                }
                _ => return None,
            };
            let c = r.now();
            r.i += 1;
            if c == b',' {
                if end == b'}' {
                    *name = r.name()?;
                }
                break;
            }
            if c != end {
                return None;
            }
            done = open.pop()?.0;
        }
    }
}

/// A text as it stands in there, with its marks.
pub fn quote(text: &str) -> String {
    let mut o = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => o.extend(['\\', c]),
            '\n' => o.push_str("\\n"),
            c if c < ' ' => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
