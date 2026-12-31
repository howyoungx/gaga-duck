//! The door plate of a pet, and the slip that its host writes for it: how they are written, and read (docs/architecture.md, "公开的格式").
//!
//! Anybody can write one, so nothing in here is believed: out come numbers and nothing else, and if one thing is wrong with a paper there
//! is no paper.
use super::json::{self, Json, Limits};
use super::{words, PAGE};
use crate::grow::{self, Stage};
use crate::memory::Memory;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    /// Which of words::SPECIES; 0: one that we do not know, and that comes in a box.
    pub species: u8,
    /// Which of words::FIRST and SECOND, or a number beyond them.
    pub name: [u16; 2],
    /// As `Memory::wear`.
    pub wear: u8,
    pub stage: Stage,
    /// As `grow::nature`.
    pub temper: u8,
    /// Bits: words::CAN.
    pub can: u16,
    /// The number at its door; and that of this one visit. 0: none.
    pub door: u32,
    pub visit: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slip {
    /// The door and the visit from its card.
    pub to: u32,
    pub visit: u32,
    /// Its host.
    pub species: u8,
    pub name: [u16; 2],
    /// 1 + which of words::DID; 0: nothing.
    pub did: [u8; 4],
    /// 1 + which of words::GIFTS; 0: nothing.
    pub gift: u8,
    /// Which of words::SLIPS, or a number beyond them.
    pub say: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paper {
    Card(Card),
    Slip(Slip),
}

/// The least that is needed for a paper, and the most there may be in one.
const PAPER: Limits = Limits { bytes: 512, deep: 3, items: 32 };
const LINK: usize = 2048;
const MARK: &str = "v1.";
/// Nobody can mistake one of them for another.
const LETTERS: &[u8; 31] = b"23456789abcdefghjkmnpqrstuvwxyz";
/// So many letters has the number of a door, and that of a visit.
pub const DOOR: usize = 6;
pub const VISIT: usize = 4;
/// There are so many different ones of them: 1 to that.
pub const fn most(long: usize) -> u32 {
    31u32.pow(long as u32)
}

/// A number of a door or a visit as people read it. (It counts from 1.)
pub fn letters(n: u32, long: usize) -> String {
    let n = n.saturating_sub(1);
    (0..long).rev().map(|i| LETTERS[(n / most(i) % 31) as usize] as char).collect()
}
/// And the other way round.
pub fn number(text: &str, long: usize) -> Option<u32> {
    if text.len() != long {
        return None;
    }
    Some(text.bytes().try_fold(0, |n, c| Some(n * 31 + LETTERS.iter().position(|l| *l == c)? as u32))? + 1)
}

/// How a word has to look. It need not be one that we know.
fn word(j: &Json) -> Option<&str> {
    j.text().filter(|t| (1..=16).contains(&t.len()) && t.bytes().all(|c| matches!(c, b'a'..=b'z' | b'0'..=b'9' | b'_')))
}
/// Which of the list that is, if there is anything at all under this name. The outer one is None: this is no paper.
fn which(of: Option<&Json>, list: &[&str]) -> Option<Option<usize>> {
    let Some(j) = of else { return Some(None) };
    let w = word(j)?;
    Some(list.iter().position(|l| *l == w))
}
/// The same for several of them.
fn all(of: Option<&Json>, most: usize, list: &[&str]) -> Option<Vec<usize>> {
    let Some(j) = of else { return Some(Vec::new()) };
    let words = j.list().filter(|l| l.len() <= most)?;
    let found: Option<Vec<_>> = words.iter().map(|w| which(Some(w), list)).collect();
    Some(found?.into_iter().flatten().collect())
}
fn whole(j: &Json) -> Option<u16> {
    j.num().filter(|n| (0.0..=9999.0).contains(n) && n.fract() == 0.0).map(|n| n as u16)
}
fn name(j: &Json) -> Option<[u16; 2]> {
    match j.list()? {
        [a, b] => Some([whole(a)?, whole(b)?]),
        _ => None,
    }
}
fn species(j: &Json) -> Option<u8> {
    Some(which(Some(j.get("species")?), words::SPECIES)?.unwrap_or(0) as u8)
}
fn from_one(k: Option<usize>) -> u8 {
    k.map_or(0, |k| k as u8 + 1)
}

/// None: with one thing wrong it is no paper.
pub fn read(text: &str) -> Option<Paper> {
    let j = json::read(text, PAPER)?;
    if j.get("v")?.num()? != 1.0 {
        return None;
    }
    let visit = |j: &Json| number(j.text()?, VISIT);
    match j.get("kind")?.text()? {
        "card" => {
            let look = j.get("look");
            if look.is_some_and(|l| !matches!(l, Json::Map(_))) {
                return None;
            }
            let look = |name: &str, list: &[&str]| which(look.and_then(|l| l.get(name)), list);
            Some(Paper::Card(Card {
                species: species(&j)?,
                name: name(j.get("name")?)?,
                wear: from_one(look("wear", &words::WEARS)?),
                stage: [Stage::Fluff, Stage::Lanky, Stage::Grown][look("stage", &words::STAGES)?.unwrap_or(2)],
                temper: which(j.get("temper"), &words::TEMPERS)?.unwrap_or(0) as u8,
                can: all(j.get("can"), 8, words::CAN)?.into_iter().fold(0, |o, k| o | 1 << k),
                door: number(j.get("door")?.text()?, DOOR)?,
                visit: match j.get("visit") {
                    Some(v) => visit(v)?,
                    None => 0,
                },
            }))
        }
        "slip" => {
            let host = j.get("host")?;
            let mut did = [0; 4];
            did.iter_mut().zip(all(j.get("did"), 4, words::DID)?).for_each(|(to, k)| *to = k as u8 + 1);
            Some(Paper::Slip(Slip {
                to: number(j.get("to")?.text()?, DOOR)?,
                visit: visit(j.get("visit")?)?,
                species: species(host)?,
                name: name(host.get("name")?)?,
                did,
                gift: from_one(which(j.get("gift"), &words::GIFTS)?),
                say: match j.get("say") {
                    Some(n) => whole(n)?.min(255) as u8,
                    None => 0,
                },
            }))
        }
        _ => None,
    }
}

/// In one line, without a blank in it. (Whoever is none that we know has a word for that, too.)
pub fn write(p: &Paper) -> String {
    let kind = |k: u8| words::SPECIES.get(k as usize).filter(|w| !w.is_empty()).copied().unwrap_or("unknown");
    let list = |all: &mut dyn Iterator<Item = &&str>| all.map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(",");
    match p {
        Paper::Card(c) => {
            let wear = (c.wear as usize).checked_sub(1).and_then(|k| words::WEARS.get(k)).map_or(String::new(), |w| format!("\"wear\":\"{w}\","));
            let visit = if c.visit > 0 { format!(",\"visit\":\"{}\"", letters(c.visit, VISIT)) } else { String::new() };
            format!(
                "{{\"v\":1,\"kind\":\"card\",\"species\":\"{}\",\"name\":[{},{}],\"look\":{{{wear}\"stage\":\"{}\"}},\"temper\":\"{}\",\"can\":[{}],\"door\":\"{}\"{visit}}}",
                kind(c.species), c.name[0], c.name[1], words::STAGES[c.stage as usize], words::TEMPERS[(c.temper as usize).min(6)],
                list(&mut words::CAN.iter().enumerate().filter(|q| c.can >> q.0 & 1 == 1).map(|q| q.1)), letters(c.door, DOOR),
            )
        }
        Paper::Slip(s) => {
            let gift = (s.gift as usize).checked_sub(1).and_then(|k| words::GIFTS.get(k)).map_or(String::new(), |w| format!(",\"gift\":\"{w}\""));
            format!(
                "{{\"v\":1,\"kind\":\"slip\",\"to\":\"{}\",\"visit\":\"{}\",\"host\":{{\"species\":\"{}\",\"name\":[{},{}]}},\"did\":[{}]{gift},\"say\":{}}}",
                letters(s.to, DOOR), letters(s.visit, VISIT), kind(s.species), s.name[0], s.name[1],
                list(&mut s.did.iter().filter_map(|k| words::DID.get((*k as usize).checked_sub(1)?))), s.say,
            )
        }
    }
}

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// What stands in a link behind the `#`.
pub fn fold(p: &Paper) -> String {
    let mut o = String::from(MARK);
    for three in write(p).as_bytes().chunks(3) {
        let n = three.iter().chain(&[0; 2]).take(3).fold(0u32, |n, b| n << 8 | *b as u32);
        (0..=three.len()).for_each(|i| o.push(DIGITS[(n >> (18 - 6 * i) & 63) as usize] as char));
    }
    o
}
/// The whole link.
pub fn link(p: &Paper) -> String {
    format!("{PAGE}#{}", fold(p))
}

/// From a whole link, or from what stands behind its `#`. Nobody looks at the rest of it.
pub fn unfold(text: &str) -> Option<Paper> {
    let text = text.trim();
    if text.len() > LINK {
        return None;
    }
    let text = text.split_once('#').map_or(text, |q| q.1).strip_prefix(MARK)?;
    let mut bytes = Vec::with_capacity(text.len());
    for four in text.as_bytes().chunks(4) {
        let n = four.iter().try_fold(0u32, |n, c| Some(n << 6 | DIGITS.iter().position(|d| d == c)? as u32))?;
        // (So many bits are left over at the end; whoever hides something in them has not written this with us.)
        let (n, left) = (n << (6 * (4 - four.len())), four.len() - 1);
        if left == 0 || left < 3 && n << (8 + 8 * left) != 0 {
            return None;
        }
        bytes.extend_from_slice(&n.to_be_bytes()[1..=left]);
    }
    read(std::str::from_utf8(&bytes).ok()?)
}

/// Its own card, for this visit: if it has a plate.
pub fn mine(m: &Memory, visit: u32) -> Option<Card> {
    if m.town.door == 0 {
        return None;
    }
    let learnt = (m.grow.class / 4).min(3);
    Some(Card {
        species: 1, name: m.town.name, wear: m.wear, stage: m.grow.stage(), temper: grow::nature(m) as u8, can: (1 << (5 + learnt)) - 1, door: m.town.door, visit,
    })
}
