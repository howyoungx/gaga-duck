//! What it can have for its corner, and what that costs.
use super::{later, owns, POND};
use crate::acts::{deliver, Act};
use crate::memory::Memory;
use crate::pet::{Ask, Pet};
use crate::props::{gifts, souvenir};

/// Its number never changes: that is on disk.
pub struct Item {
    pub no: u8,
    pub name: &'static str,
    /// In peas; 0: it cannot be bought.
    pub price: u32,
}
const fn item(no: u8, name: &'static str, price: u32) -> Item {
    Item { no, name, price }
}
/// 0 is its jar: that is always there, and nobody chooses it.
pub const ITEMS: [Item; 12] = [
    item(1, "小花盆", 12), item(2, "热可可", 8), item(3, "雪鸭子", 10), item(4, "小提灯", 20), item(5, "小杠铃", 15), item(6, "厚书", 10),
    item(7, "小木盆", 14), item(8, "一颗蛋", 25), item(9, "圆毯子", 18), item(10, "小风车", 22), item(11, "门牌", 16), item(12, "蛋壳", 0),
];

/// What the menu calls it. None: a number this version does not know, or one that is not to be chosen.
pub fn name(no: u8) -> Option<&'static str> {
    match no {
        16..=23 => return later::NAMES.get(no as usize - 16).filter(|_| later::READY).copied(),
        24..=31 => return gifts::NAMES.get(no as usize - 24).filter(|_| gifts::READY).copied(),
        _ => {}
    }
    if no >= POND {
        return souvenir::NAMES.get((no - POND) as usize).copied();
    }
    ITEMS.iter().find(|i| i.no == no).map(|i| i.name)
}
/// The shop in the menu: number, words, and whether it can pay for it. What it has is no longer there.
pub fn lines(m: &Memory) -> Vec<(u8, String, bool)> {
    let peas = m.grow.peas();
    ITEMS.iter().filter(|i| i.price > 0 && !m.grow.has(i.no)).map(|i| {
        let can = i.price <= peas;
        (i.no, if can { format!("{}（{} 颗）", i.name, i.price) } else { format!("{}（还差 {} 颗）", i.name, i.price - peas) }, can)
    }).collect()
}
/// They have chosen it: it is paid for, and belongs to it, at once. Then it is brought.
pub(crate) fn buys(p: &mut Pet, no: u8) -> Option<Box<dyn Act>> {
    let i = ITEMS.iter().find(|i| i.no == no && i.price > 0)?;
    if owns(&p.memory, no) || i.price > p.memory.grow.peas() {
        return None;
    }
    let g = &mut p.memory.grow;
    g.spent += i.price;
    g.gain(no);
    // (Whoever buys something wants to see it.)
    g.out = true;
    super::nest::sets(g, no);
    p.ask(Ask::Save);
    deliver::brings(p, no)
}
