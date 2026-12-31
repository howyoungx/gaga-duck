//! Both ends of the line on which other programs of this computer call the duck: `serve` talks with them, `tend` is
//! where the duck picks it up. Between the two lie small files in its folder. Nothing in here belongs to one system: the Mac shell has the
//! same file.
//!
//! With the others it speaks MCP, a line of JSON for each message: as of 2026-07-28, where every request says for itself what it is, and as of
//! 2025-11-25 and before, where they shake hands first. What they may ask for, and get to know, is a list of words (town/claw.rs); the files
//! hold only the places in it. There is no port.
use gaga_core::pet::Pet;
use gaga_core::town::claw::{self, Ask, Reply, READY};
use gaga_core::town::json::{quote, read, Json, Limits};
use gaga_core::town::words::{STAGES, TEMPERS};
use std::fs::{self, File};
use std::io::{self, BufRead, Read, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

const MODERN: &str = "2026-07-28";
/// The newest one first.
const LEGACY: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const LIMITS: Limits = Limits { bytes: 64 * 1024, deep: 16, items: 2000 };

/// A call, and what comes back. Each is one line of numbers: 1 (what kind of file this is), the number of the call, and the rest of it.
const ASK: &str = "claw.ask";
const DID: &str = "claw.did";
const LONG: u64 = 60;
/// The number of a call is when it was made (thousandths of a second), and three digits more. After so long nobody waits for it any more.
const STALE: i64 = 5000;
const WAITS: Duration = Duration::from_secs(3);
const LOOKS: Duration = Duration::from_millis(60);

/// We were started to be talked to, and not to show a duck.
pub fn called() -> bool {
    READY && std::env::args_os().any(|a| a == "--claw")
}

/// Talks with the other program until that has had enough. `folder`: where the duck keeps its things.
pub fn serve(folder: &Path) {
    // (Nothing is to be said about it if they are gone: nobody is there to read that.)
    let _ = talk(&mut io::stdin().lock(), &mut io::stdout().lock(), &mut |ask| ring(folder, ask));
}

fn talk(from: &mut dyn BufRead, to: &mut dyn Write, ring: &mut dyn FnMut(Ask) -> Reply) -> io::Result<()> {
    let mut line = Vec::new();
    loop {
        line.clear();
        // One that is too long is read to its end all the same, or its rest would be taken for the next one.
        let (mut ended, mut much) = (false, false);
        while !ended {
            let some = from.fill_buf()?;
            if some.is_empty() {
                break;
            }
            let end = some.iter().position(|c| *c == b'\n');
            let n = end.unwrap_or(some.len());
            much |= line.len() + n > LIMITS.bytes;
            if !much {
                line.extend_from_slice(&some[..n]);
            }
            ended = end.is_some();
            from.consume(n + ended as usize);
        }
        if !ended && line.is_empty() && !much {
            return Ok(());
        }
        let text = std::str::from_utf8(&line).ok().map(|t| t.trim_start_matches('\u{feff}').trim());
        let says = match text {
            _ if much => Some(error("null", -32700, "Message too long", None)),
            None => Some(error("null", -32700, "Parse error", None)),
            Some("") => None,
            Some(t) => answer(t, ring),
        };
        if let Some(says) = says {
            to.write_all(format!("{says}\n").as_bytes())?;
            to.flush()?;
        }
    }
}

fn error(id: &str, code: i32, words: &str, data: Option<String>) -> String {
    let data = data.map_or(String::new(), |d| format!(r#","data":{d}"#));
    format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":{}{data}}}}}"#, quote(words))
}
fn server() -> String {
    format!(r#"{{"name":"gaga","title":"GAGA 桌面小鸭","version":"{}"}}"#, env!("CARGO_PKG_VERSION"))
}
fn list(words: &[&str]) -> String {
    format!("[{}]", words.iter().map(|w| quote(w)).collect::<Vec<_>>().join(","))
}

const ABOUT: &str = "GAGA 是桌面上的一只鸭子，嘴硬。活干完了、砸了、要人过来时，用 gaga_say 告诉它一声，它会用纸杯电话接起来，用自己的话转告人。说哪句由它挑，你只说为什么。ok 为 false 是平常事（它在睡、在忙、没开），不用重试，也不用告诉人。";

/// One message, and what is to be said to it. None: nothing.
fn answer(text: &str, ring: &mut dyn FnMut(Ask) -> Reply) -> Option<String> {
    let Some(m) = read(text, LIMITS) else { return Some(error("null", -32700, "Parse error", None)) };
    let wrong = |id: &str| Some(error(id, -32600, "Invalid Request", None));
    if !matches!(m, Json::Map(_)) {
        return wrong("null");
    }
    let id = match m.get("id") {
        Some(Json::Text(t)) => Some(quote(t)),
        Some(Json::Num(n)) => Some(n.to_string()),
        Some(_) => return wrong("null"),
        None => None,
    };
    let method = m.get("method").and_then(Json::text);
    // What wants no answer gets none; nor does an answer: we have asked nothing.
    if id.is_none() && method.is_some() || method.is_none() && (m.get("result").is_some() || m.get("error").is_some()) {
        return None;
    }
    let id = id.unwrap_or("null".into());
    let (Some(method), Some("2.0")) = (method, m.get("jsonrpc").and_then(Json::text)) else { return wrong(&id) };
    let none = Json::Map(Vec::new());
    let params = m.get("params").unwrap_or(&none);
    // Whoever says which version this is speaks the new way.
    let meta = params.get("_meta");
    let version = meta.and_then(|q| q.get("io.modelcontextprotocol/protocolVersion"));
    let modern = version.is_some() || method == "server/discover";
    if modern {
        let able = meta.and_then(|q| q.get("io.modelcontextprotocol/clientCapabilities"));
        let Some(version) = version.and_then(Json::text) else {
            return Some(error(&id, -32602, "Missing io.modelcontextprotocol/protocolVersion in _meta", None));
        };
        if version != MODERN {
            let data = format!(r#"{{"supported":{},"requested":{}}}"#, list(&[MODERN]), quote(version));
            return Some(error(&id, -32022, "Unsupported protocol version", Some(data)));
        }
        if !matches!(able, Some(Json::Map(_))) {
            return Some(error(&id, -32602, "Missing io.modelcontextprotocol/clientCapabilities in _meta", None));
        }
    }
    let lasts = if modern { r#","ttlMs":3600000,"cacheScope":"public""# } else { "" };
    let result = match method {
        "server/discover" => format!(r#""supportedVersions":{},"capabilities":{{"tools":{{}}}},"instructions":{}{lasts}"#, list(&[MODERN]), quote(ABOUT)),
        "initialize" if !modern => {
            let wants = params.get("protocolVersion").and_then(Json::text);
            let version = LEGACY.into_iter().find(|v| Some(*v) == wants).unwrap_or(LEGACY[0]);
            format!(r#""protocolVersion":"{version}","capabilities":{{"tools":{{}}}},"serverInfo":{},"instructions":{}"#, server(), quote(ABOUT))
        }
        "ping" => String::new(),
        "tools/list" => format!(r#""tools":{}{lasts}"#, tools()),
        "tools/call" => match call(params, ring) {
            Some(r) => r,
            None => return Some(error(&id, -32602, "Unknown tool", None)),
        },
        _ => return Some(error(&id, -32601, "Method not found", None)),
    };
    let result = if modern {
        format!(r#""resultType":"complete",{result}{}"_meta":{{"io.modelcontextprotocol/serverInfo":{}}}"#, if result.is_empty() { "" } else { "," }, server())
    } else {
        result
    };
    Some(format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{{result}}}}}"#))
}

fn tools() -> String {
    let because = |about: &str| format!(r#""because":{{"type":"string","enum":{},"description":{}}}"#, list(&claw::BECAUSE), quote(about));
    let tool = |name: &str, title: &str, about: &str, takes: String, needs: &str, reads: bool| {
        format!(
            r#"{{"name":"{name}","title":{},"description":{},"inputSchema":{{"type":"object","properties":{{{takes}}}{needs},"additionalProperties":false}},"annotations":{{"readOnlyHint":{reads},"destructiveHint":false,"openWorldHint":false}}}}"#,
            quote(title), quote(about)
        )
    };
    format!(
        "[{},{},{}]",
        tool("gaga_status", "看看鸭子", "桌面上的鸭子 GAGA 这会儿在干嘛、心情怎么样、多大了、什么性子、现在叫它接不接（free）。", String::new(), "", true),
        tool(
            "gaga_act", "叫鸭子动一下", "打纸杯电话叫 GAGA 做一个小动作。它偶尔不肯，did 会是 refused。一分钟最多 6 次。",
            format!(r#""act":{{"type":"string","enum":{},"description":"做哪个动作"}},{}"#, list(&claw::ACTS), because("为什么，可以不填")), r#","required":["act"]"#, false
        ),
        tool(
            "gaga_say", "让鸭子转告人", "活干完了、砸了、要人过来时，打纸杯电话告诉 GAGA，它用自己的话转告人。只说为什么，说哪句由它挑。一分钟最多 6 次。",
            because("为什么找它：task_done 做完了，task_failed 没做成，need_you 要人过来，still_working 还在做，hello 打招呼，good_night 收工"), r#","required":["because"]"#, false
        ),
    )
}

/// None: there is no such tool.
fn call(params: &Json, ring: &mut dyn FnMut(Ask) -> Reply) -> Option<String> {
    let args = params.get("arguments");
    // Where that word stands in the list, from 1 on. 0: there is none.
    let find = |name: &str, all: &[&str], must: bool| match args.and_then(|a| a.get(name)) {
        None if !must => Ok(0),
        q => q.and_then(Json::text).and_then(|w| all.iter().position(|k| *k == w)).map(|i| i as u32 + 1).ok_or_else(|| format!("{name} 只能是：{}", all.join("、"))),
    };
    let ask = match params.get("name").and_then(Json::text)? {
        "gaga_status" => Ok([0; 3]),
        "gaga_act" => find("act", &claw::ACTS, true).and_then(|a| Ok([1, a, find("because", &claw::BECAUSE, false)?])),
        "gaga_say" => find("because", &claw::BECAUSE, true).map(|b| [2, 0, b]),
        _ => return None,
    };
    Some(match ask {
        Ok(ask) => {
            let o = tells(ring(ask));
            format!(r#""content":[{{"type":"text","text":{}}}],"structuredContent":{o},"isError":false"#, quote(&o))
        }
        Err(words) => format!(r#""content":[{{"type":"text","text":{}}}],"isError":true"#, quote(&words)),
    })
}

fn tells(r: Reply) -> String {
    match r {
        Reply::Is { doing, mood, stage, temper, free } => format!(
            r#"{{"ok":true,"doing":"{}","mood":"{}","stage":"{}","temper":"{}","free":{free}}}"#,
            claw::DOING[doing as usize], claw::MOODS[mood as usize], STAGES[stage as usize], TEMPERS[temper as usize]
        ),
        Reply::Did { act, said } => {
            let did = act.map_or(String::new(), |a| format!(r#""did":"{}","#, claw::ACTS.get(a as usize).unwrap_or(&claw::REFUSED)));
            // (The number is what others may count on. The words are for whoever would like to know what they have brought about.)
            let words = claw::said(said).map_or(String::new(), |w| format!(r#","words":{}"#, quote(w)));
            format!(r#"{{"ok":true,{did}"said":{said}{words}}}"#)
        }
        Reply::No(why) => {
            let why = claw::WHY[why as usize];
            let hint = if why == "off" { r#","hint":"人还没让你叫它。在鸭子身上点右键，设置，勾上「让我的 agent 叫它」。""# } else { "" };
            format!(r#"{{"ok":false,"why":"{why}"{hint}}}"#)
        }
    }
}

fn no(why: &str) -> Reply {
    Reply::No(claw::WHY.iter().position(|w| *w == why).unwrap_or(0) as u8)
}
fn millis() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// The line in there; None: there is none. (More than we would write is nothing of ours, whoever put it there.)
fn look(file: &Path) -> Option<String> {
    let mut text = Vec::new();
    File::open(file).ok()?.take(LONG + 1).read_to_end(&mut text).ok()?;
    Some(String::from_utf8(text).unwrap_or_default())
}
/// The number of the call, and what comes behind it.
fn numbers(line: &str) -> Option<(u64, Vec<u32>)> {
    let line = line.strip_suffix('\n').unwrap_or(line);
    if line.len() as u64 >= LONG || !line.bytes().all(|c| c.is_ascii_digit() || c == b' ') {
        return None;
    }
    let mut all = line.strip_prefix("1 ")?.split(' ');
    Some((all.next()?.parse().ok()?, all.map(|n| n.parse().ok()).collect::<Option<_>>()?))
}
/// Beside it first, and then in its place in one go: nobody finds half a line.
fn put(folder: &Path, name: &str, number: u64, rest: &[u32]) -> io::Result<()> {
    let line = [1, number].into_iter().chain(rest.iter().map(|n| *n as u64)).map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
    // (Two of us may be at it at the same moment.)
    let new = folder.join(format!("{name}.{}", std::process::id()));
    let done = fs::write(&new, line + "\n").and_then(|_| fs::rename(&new, folder.join(name)));
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done
}

/// Calls the duck on the desktop, and waits for what it says.
fn ring(folder: &Path, ask: Ask) -> Reply {
    // What people have set stands in the file it remembers everything in: of that we only look for this one line. As long as they have not
    // allowed it the duck does not even look, so there is no use in waiting for it.
    let Ok(kept) = fs::read_to_string(folder.join("gaga.save")) else { return no("not_running") };
    if !kept.lines().any(|l| l.trim() == "claw 1") {
        return no("off");
    }
    let (began, file) = (Instant::now(), folder.join(ASK));
    // Somebody else is on the line.
    while file.exists() && began.elapsed() < WAITS / 2 {
        std::thread::sleep(LOOKS);
    }
    let number = millis() * 1000 + std::process::id() as u64 % 1000;
    if put(folder, ASK, number, &ask).is_err() {
        return no("not_running");
    }
    let (began, back) = (Instant::now(), folder.join(DID));
    while began.elapsed() < WAITS {
        std::thread::sleep(LOOKS);
        if let Some((n, rest)) = look(&back).and_then(|l| numbers(&l)) {
            if n == number {
                let _ = fs::remove_file(&back);
                return Reply::of(&rest).unwrap_or(no("not_running"));
            }
        }
    }
    if look(&file).and_then(|l| numbers(&l)).is_some_and(|q| q.0 == number) {
        let _ = fs::remove_file(&file);
    }
    no("not_running")
}

/// Every half second, as long as people let others call it.
pub fn tend(pet: &mut Pet, folder: &Path) {
    let file = folder.join(ASK);
    let Some(line) = look(&file) else { return };
    let _ = fs::remove_file(&file);
    let Some((number, rest)) = numbers(&line) else { return };
    let (age, Ok(ask)) = (millis() as i64 - (number / 1000) as i64, <Ask>::try_from(rest)) else { return };
    if !(-1000..=STALE).contains(&age) {
        return;
    }
    if let Some(r) = pet.rings(number, ask) {
        let _ = put(folder, DID, number, &r.numbers());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gaga_core::util::Now;

    fn says(lines: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut ring = |ask: Ask| match ask {
            [0, ..] => Reply::Is { doing: 0, mood: 3, stage: 2, temper: 1, free: true },
            [1, 3, _] => Reply::Did { act: Some(8), said: 1 },
            [1, a, _] => Reply::Did { act: Some(a as u8 - 1), said: 0 },
            [_, _, 6] => no("off"),
            _ => Reply::Did { act: None, said: 1 },
        };
        talk(&mut lines.as_bytes(), &mut out, &mut ring).unwrap();
        let out = String::from_utf8(out).unwrap();
        // Whatever it writes is a message, one to a line.
        for l in out.lines() {
            let m = read(l, Limits { bytes: 1 << 20, ..LIMITS }).unwrap_or_else(|| panic!("{l}"));
            assert_eq!(m.get("jsonrpc").and_then(Json::text), Some("2.0"), "{l}");
            assert!(m.get("id").is_some() && m.get("result").is_some() != m.get("error").is_some(), "{l}");
        }
        out.lines().map(String::from).collect()
    }

    const NEW: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}"#;

    #[test]
    fn it_speaks_the_new_way() {
        let v = env!("CARGO_PKG_VERSION");
        let said = says(&format!(
            "{}\n{}\n{}\n{}\n{}\n",
            format!(r#"{{"jsonrpc":"2.0","id":"d-1","method":"server/discover","params":{{{NEW}}}}}"#),
            format!(r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{{NEW}}}}}"#),
            format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"gaga_status","arguments":{{}},{NEW}}}}}"#),
            NEW.replace("2026-07-28", "1900-01-01").replacen("", r#"{"jsonrpc":"2.0","id":4,"method":"tools/list","params":{"#, 1) + "}}",
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}"#,
        ));
        let own = format!(r#""_meta":{{"io.modelcontextprotocol/serverInfo":{{"name":"gaga","title":"GAGA 桌面小鸭","version":"{v}"}}}}"#);
        assert_eq!(said.len(), 5);
        assert_eq!(said[0], format!(r#"{{"jsonrpc":"2.0","id":"d-1","result":{{"resultType":"complete","supportedVersions":["2026-07-28"],"capabilities":{{"tools":{{}}}},"instructions":"{ABOUT}","ttlMs":3600000,"cacheScope":"public",{own}}}}}"#));
        assert!(said[1].starts_with(r#"{"jsonrpc":"2.0","id":2,"result":{"resultType":"complete","tools":[{"name":"gaga_status","#));
        assert!(said[1].ends_with(&format!(r#"],"ttlMs":3600000,"cacheScope":"public",{own}}}}}"#)));
        let is = r#"{"ok":true,"doing":"idle","mood":"calm","stage":"grown","temper":"bookish","free":true}"#;
        assert_eq!(said[2], format!(r#"{{"jsonrpc":"2.0","id":3,"result":{{"resultType":"complete","content":[{{"type":"text","text":{}}}],"structuredContent":{is},"isError":false,{own}}}}}"#, quote(is)));
        assert_eq!(said[3], r#"{"jsonrpc":"2.0","id":4,"error":{"code":-32022,"message":"Unsupported protocol version","data":{"supported":["2026-07-28"],"requested":"1900-01-01"}}}"#);
        assert!(said[4].contains(r#""id":5,"error":{"code":-32602"#));
    }

    #[test]
    fn it_speaks_the_old_way() {
        let said = says(concat!(
            r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"x","version":"1"}}}"#, "\r\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, "\n",
            r#"{"jsonrpc":"2.0","id":"p","method":"ping"}"#, "\n",
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2031-01-01"}}"#, "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"gaga_say","arguments":{"because":"task_done","text":"say this"}}}"#, "\n",
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"gaga_act","arguments":{"act":"shake"}}}"#, "\n",
            r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"gaga_act","arguments":{"act":"quit"}}}"#, "\n",
            r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"gaga_say","arguments":{"because":"good_night"}}}"#, "\n",
            // (No newline behind the last one.)
            r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"gaga_quit"}}"#,
        ));
        assert_eq!(said.len(), 8);
        assert!(said[0].starts_with(r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"gaga","#));
        assert_eq!(said[1], r#"{"jsonrpc":"2.0","id":"p","result":{}}"#);
        assert!(said[2].contains(r#""protocolVersion":"2025-11-25""#) && !said[2].contains("resultType"));
        assert!(said[3].contains(r#""structuredContent":{"ok":true,"said":1,"words":"哦，做完了。一般。"},"isError":false"#), "{}", said[3]);
        assert!(said[4].contains(r#""structuredContent":{"ok":true,"did":"refused","said":1,"#));
        assert!(said[5].contains(r#""text":"act 只能是：wave、nod、shake、hop、flap、shrug、curl、bow"}],"isError":true"#), "{}", said[5]);
        assert!(said[6].contains(r#"{"ok":false,"why":"off","hint":""#) && said[6].contains(r#""isError":false"#));
        assert_eq!(said[7], r#"{"jsonrpc":"2.0","id":6,"error":{"code":-32602,"message":"Unknown tool"}}"#);
    }

    #[test]
    fn it_keeps_its_countenance() {
        let long = format!("{}\n", "x".repeat(200_000));
        let deep = format!("{}\n", "[".repeat(40));
        let said = says(&format!(
            "not json\n\n{long}{deep}[]\n{}\n{}\n{}\n{}\n{}\n",
            r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#,
            r#"{"jsonrpc":"1.0","id":7,"method":"ping"}"#,
            r#"{"jsonrpc":"2.0","id":8,"method":"resources/list"}"#,
            r#"{"jsonrpc":"2.0","id":9,"result":{}}"#,
            r#"{"jsonrpc":"2.0","id":10,"method":"ping"}"#,
        ));
        let codes: Vec<_> = said.iter().map(|l| read(l, LIMITS).unwrap().get("error").and_then(|e| e.get("code")).and_then(Json::num).unwrap_or(0.0) as i32).collect();
        assert_eq!(codes, [-32700, -32700, -32700, -32600, -32600, -32600, -32601, 0]);
        // A thousand lines of nonsense, some of them nearly right.
        let mut rng = gaga_core::util::Rng::new(5);
        let good = format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"gaga_act","arguments":{{"act":"wave"}},{NEW}}}}}"#);
        let mut all = String::new();
        for k in 0..1000 {
            let mut l: Vec<char> = good.chars().collect();
            for _ in 0..1 + k % 9 {
                let i = rng.below(l.len());
                match rng.below(3) {
                    0 => l[i] = char::from(33 + rng.below(90) as u8),
                    1 => _ = l.remove(i),
                    _ => l.insert(i, *rng.pick(&['"', '{', '}', '\\', '鸭', ','])),
                }
            }
            all.extend(l);
            all.push('\n');
        }
        says(&all);
        let mut out = Vec::new();
        talk(&mut &b"\xff\xfe\x00\n\x80"[..], &mut out, &mut |_| no("off")).unwrap();
        assert_eq!(String::from_utf8(out).unwrap().lines().count(), 2);
    }

    #[test]
    fn both_ends_meet() {
        let folder = std::env::temp_dir().join(format!("gaga-claw-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        assert_eq!(ring(&folder, [0; 3]), no("not_running"));
        let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, ..Now::default() };
        let mut p = Pet::new(3, now);
        p.memory.born = 1.7e9;
        p.begin();
        // (First it says hello.)
        for k in 0..250 {
            p.tick(0.05, now.later(k as f64 * 0.05));
        }
        fs::write(folder.join("gaga.save"), p.save()).unwrap();
        // Not allowed: the other end is told at once, and leaves nothing there.
        assert_eq!(ring(&folder, [2, 0, 1]), no("off"));
        assert!(!folder.join(ASK).exists());
        p.settings.claw = true;
        fs::write(folder.join("gaga.save"), p.save()).unwrap();
        // Too old, not ours, or nothing one can ask for: gone, and nothing has come of it.
        for line in ["1 5000 2 0 1\n".to_string(), format!("1 {} 7 0 1", millis() * 1000), "2 3".into(), "rm -rf".into(), "9".repeat(5000), format!("1 {} 2 0 1 1", millis() * 1000)] {
            fs::write(folder.join(ASK), &line).unwrap();
            tend(&mut p, &folder);
            assert!(!folder.join(ASK).exists() && !folder.join(DID).exists() && p.doing() != "claw", "{line}");
        }
        let there = folder.clone();
        let other = std::thread::spawn(move || (ring(&there, [0; 3]), ring(&there, [2, 0, 1]), ring(&there, [2, 0, 1])));
        while !other.is_finished() {
            tend(&mut p, &folder);
            std::thread::sleep(Duration::from_millis(100));
        }
        let (is, did, again) = other.join().unwrap();
        assert!(matches!(is, Reply::Is { free: true, .. }), "{is:?}");
        assert!(matches!(did, Reply::Did { act: None, said: 1.. }), "{did:?}");
        assert_eq!((again, p.doing()), (no("busy"), "claw"));
        // Nobody picks it up.
        let began = Instant::now();
        assert_eq!(ring(&folder, [0; 3]), no("not_running"));
        assert!(began.elapsed() < WAITS + Duration::from_secs(1));
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
        fs::remove_dir_all(&folder).unwrap();
    }
}
