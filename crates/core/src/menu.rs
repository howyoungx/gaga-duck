//! The right-click menu, as a list. The Windows program shows it as a native menu, the page as its own.
use crate::acts::{care, gloom, idle::Idle, notebook, sign, skill, together::{school, DEEDS}, trip, visit, year, Touch};
use crate::brain::{night, Wish};
use crate::dress::THINGS;
use crate::grow::{self, body, later, nest, shop, Stage};
use crate::lines::{self, Lately};
use crate::memory::Memory;
use crate::mood::{today, Band};
use crate::pet::{Ask, Pet};
use crate::pond::LETTERS;
use crate::props::{food, souvenir};
use crate::town::{self, words};

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    /// `id` 0 cannot be chosen: a line to read.
    Do { id: u32, text: String, on: bool, ticked: bool },
    Sub { text: String, items: Vec<Item> },
    Line,
}

fn item(id: u32, text: &str) -> Item {
    Item::Do { id, text: text.into(), on: true, ticked: false }
}
fn choice(id: u32, text: &str, ticked: bool) -> Item {
    Item::Do { id, text: text.into(), on: true, ticked }
}
fn note(text: String) -> Item {
    Item::Do { id: 0, text, on: false, ticked: false }
}
fn sub(text: &str, items: Vec<Item>) -> Item {
    Item::Sub { text: text.into(), items }
}

pub mod id {
    pub const HIDE: u32 = 1;
    pub const QUIT: u32 = 2;
    pub const HELP: u32 = 3;
    pub const SHOW: u32 = 4;
    pub const CALL: u32 = 5;
    pub const BED: u32 = 6;
    pub const UP: u32 = 7;
    pub const ROPE: u32 = 8;
    pub const CATCH: u32 = 9;
    /// It may choose itself what they play.
    pub const ANY: u32 = 10;
    pub const ROAM: u32 = 11;
    pub const AUTOSTART: u32 = 12;
    pub const TALK: u32 = 13;
    pub const SIT: u32 = 14;
    pub const SNACK: u32 = 15;
    pub const LAMP: u32 = 16;
    /// + which of pond::LETTERS
    pub const WRITE: u32 = 32;
    /// + 0 small, 1 medium, 2 large
    pub const SIZE: u32 = 20;
    /// + 0 mute, 1 quiet, 2 normal
    pub const LOUD: u32 = 24;
    /// + 0 easy, 1 usual, 2 clinging
    pub const CLINGY: u32 = 28;
    /// + 0 never, 1 now and then, 2 often
    pub const SASS: u32 = 56;
    /// + which food
    pub const EAT: u32 = 40;
    /// Quiet company: + 0 half an hour, 1 an hour, 2 until it goes to bed; and enough of it.
    pub const QUIET: u32 = 50;
    pub const ENOUGH: u32 = 53;
    /// + which of sign::TEXTS
    pub const SIGN: u32 = 120;
    /// + 0 nothing, 1 and more: which of dress::THINGS
    pub const WEAR: u32 = 108;
    pub const SIGN_DOWN: u32 = 118;
    pub const COPY: u32 = 119;
    /// + which of BEDS, WAKES
    pub const BEDS: u32 = 60;
    pub const WAKES: u32 = 80;
    /// The time machine: three hours alone, three days alone, to the evening, to the morning, back to now.
    pub const HOURS: u32 = 100;
    pub const DAYS: u32 = 101;
    pub const EVENING: u32 = 102;
    pub const MORNING: u32 = 103;
    pub const NOW: u32 = 104;
    /// It would be home by now.
    pub const RETURN: u32 = 105;
    /// A few seconds before the end of the year.
    pub const EVE: u32 = 106;
    /// + which of together::DEEDS
    pub const DO: u32 = 160;
    /// What is in its drawer (grow/mod.rs, `ready`): its notebook, the photographs in there, its card on the clipboard.
    pub const BOOK: u32 = 200;
    pub const ALBUM: u32 = 201;
    pub const CARD: u32 = 202;
    /// Its corner is to be seen, or not.
    pub const NEST: u32 = 203;
    /// It should take something for what it has.
    pub const CURE: u32 = 204;
    /// What it has learned.
    pub const SHOW_OFF: u32 = 206;
    /// The time machine: when it was small; half grown.
    pub const SMALL: u32 = 210;
    pub const HALF: u32 = 211;
    /// And a year from now (grow/later.rs).
    pub const AHEAD: u32 = 212;
    /// + which thing (grow/shop.rs): it is bought; it is put into its corner, or taken away.
    pub const BUY: u32 = 300;
    pub const PUT: u32 = 400;
    /// From here to 599 the numbers are kept for the town: nothing else may have them.
    pub const TOWN: u32 = 500;
    /// Its door plate (town/mod.rs): it hangs there, or its back is to the front; and it is to have another name.
    pub const PLATE: u32 = 500;
    pub const NAME: u32 = 501;
    /// A neighbour is called; a guest is sent home.
    pub const KNOCK: u32 = 502;
    pub const HOME: u32 = 503;
    /// The link for a friend, and the slip for the last guest: on the clipboard.
    pub const SEND: u32 = 504;
    pub const REPLY: u32 = 505;
    /// The book of its guests; + which of them, the last one first: they are not let in any more.
    pub const GUESTS: u32 = 506;
    pub const GUEST: u32 = 510;
    pub const LAST_GUEST: u32 = 529;
    /// Other programs on this computer may call it.
    pub const CLAW: u32 = 540;
}

/// Bedtimes and times to get up that can be chosen, in minutes.
const BEDS: [u32; 9] = [20 * 60 + 30, 21 * 60, 21 * 60 + 30, 22 * 60, 22 * 60 + 30, 23 * 60, 23 * 60 + 30, 0, 60];
const WAKES: [u32; 7] = [6 * 60, 6 * 60 + 30, 7 * 60, 7 * 60 + 30, 8 * 60, 9 * 60, 10 * 60];
/// How loud "quiet" and "normal" are.
const LOUD: [f32; 2] = [0.4, 1.0];

fn clock(m: u32) -> String {
    format!("{}:{:02}", m / 60, m % 60)
}

impl Pet {
    /// One line on how it is.
    pub fn how(&self) -> String {
        if self.unborn() {
            return "一颗蛋，里面有动静".into();
        }
        if let Some(left) = self.gone() {
            return match (left / 60.0).ceil() {
                m if m <= 1.0 => "在回来的路上，快到家了".into(),
                m => format!("在芦苇塘，约 {m:.0} 分钟后回"),
            };
        }
        format!("心情 {:.0} · {}", self.mood.level, self.feels())
    }
    /// Still in the egg: there is nothing to do for it yet but to wait, and no clock to turn.
    fn unborn(&self) -> bool {
        self.memory.born <= 0.0
    }
    /// The same without the number.
    fn feels(&self) -> &'static str {
        lines::feels(self.mood.band(), self.down(), self.lately(), self.now)
    }
    /// Still calm, but it is to be seen that nobody has cared for it for hours.
    fn down(&self) -> bool {
        self.mood.down() || self.doing() == "wilt"
    }
    /// What there is to say about it before how it feels.
    fn lately(&self) -> Option<Lately> {
        let ago = |t: f64| self.now.unix - t;
        let last = |all: &[f64]| all.last().map_or(f64::MAX, |t| ago(*t));
        let (fed, played) = (last(&self.mood.meals), last(&self.mood.games));
        if self.asleep() {
            // (Its night is over, and it is just about to notice that.)
            Some(if self.bedtime() { Lately::Asleep } else { Lately::Rising })
        } else if let Some(now) = self.now_it(fed, played) {
            Some(now)
        } else if self.brooding().is_some() {
            Some(Lately::Brooding)
        } else if self.holds() && self.brain.wish != Some(Wish::SignDown) {
            // (In a moment it puts that away.)
            Some(Lately::Signing)
        } else if self.memory.home > 0.0 && ago(self.memory.home) < 900.0 {
            Some(Lately::Home)
        } else if played < 600.0 && played < fed {
            Some(Lately::Played(false))
        } else if fed < 600.0 {
            Some(Lately::Fed)
        } else if (0.0..60.0).contains(&ago(self.hand.streak.last)) {
            Some(Lately::Pinched)
        } else {
            match self.doing() {
                "walk" | "follow" => Some(Lately::Strolling),
                // (Its egg opens now: it does not sit on that any more.)
                "brood" | "give" | "madeup" | "edge" | "here" | "hello" | "react" | "tease" | "carry" | "drop" | "snap" | "show" | "peek" | "midnight" => Some(Lately::Busy),
                _ => None,
            }
        }
    }
    /// What people see it do at this moment, if that has a name: the line must not speak of something else. `fed`, `played`: so
    /// many seconds ago.
    fn now_it(&self, fed: f64, played: f64) -> Option<Lately> {
        if let Some(k) = self.together() {
            return Some(Lately::Doing(k));
        }
        // Since it began with this it has eaten, or won something.
        let since = self.act_t as f64;
        Some(match self.doing() {
            "feed" if self.act.mute() => Lately::Eating,
            "feed" if fed < since || self.mood.full(self.now) => Lately::Fed,
            "feed" => Lately::Keen,
            // (Nobody else is on that stage: it skips by itself.)
            "rope" if self.act.stage().is_none() => Lately::Film("rope"),
            "rope" | "catch" if self.act.busy() && played < since => Lately::Played(true),
            "rope" if self.act.busy() => Lately::Skipping,
            "catch" => Lately::Catching,
            crate::acts::together::BALK => Lately::Balking,
            "sleep" if self.bedtime() => Lately::Retiring,
            "sleep" => Lately::Rising,
            name @ ("butterfly" | "book" | "cocoa" | "bubbles" | "window" | "snow" | "flower" | "flap" | "upend") => Lately::Film(name),
            _ => return None,
        })
    }

    /// People have opened the menu: a game waits meanwhile. No line is longer than fourteen letters: Windows makes the
    /// whole menu as wide as the longest.
    pub fn menu(&mut self) -> Vec<Item> {
        self.touches.push(Touch::Away);
        self.brain.menu = self.now.unix;
        self.reads.begin();
        self.alone = 0.0;
        self.memory.knows |= Memory::MENU;
        let s = &self.settings;
        let mut o = Vec::new();
        let (away, egg) = (self.gone().is_some(), self.unborn());
        // At night it goes back to bed when it has been woken, by day it stays up; then bed is only a nap.
        let late = night(s, &self.now);
        if away || egg {
            o.push(note(self.how()));
        } else {
            let full = (self.mood.level / 20.0).ceil() as usize;
            o.push(note(format!("{}{} 心情 {:.0}", "♥".repeat(full), "♡".repeat(5 - full.min(5)), self.mood.level)));
            o.push(note(self.feels().into()));
        }
        o.push(Item::Line);
        if let Some(t) = &self.memory.trip {
            o.push(item(id::CALL, "喊它一声"));
            o.push(sub("寄封信", LETTERS.iter().enumerate().map(|(i, l)| item(id::WRITE + i as u32, l.0)).collect()));
            o.push(if t.snack { note("吃的放好了".into()) } else { item(id::SNACK, "放点吃的") });
            o.push(if t.lamp { note("灯亮着".into()) } else { item(id::LAMP, "留盏灯") });
        } else if !egg {
            // Asleep it gets up first, for whatever they choose.
            let asleep = self.asleep();
            if asleep {
                o.push(item(id::UP, if late { "叫醒它（陪你 20 分钟）" } else { "叫醒它" }));
            }
            if care::READY && self.memory.grow.ail.is_some() {
                o.push(item(id::CURE, "哄它吃药（它不肯）"));
            }
            if self.mood.level < 50.0 {
                o.push(item(id::SIT, "陪它坐会儿"));
            }
            if self.brooding().is_some() && !asleep {
                // Counted from the minute the clock shows.
                let left = self.memory.quiet - (self.now.unix / 60.0).floor() * 60.0;
                o.push(choice(id::ENOUGH, &format!("安静陪着，到 {}", clock(self.now.later(left).minutes())), true));
            }
            if !matches!(o.last(), Some(Item::Line)) {
                o.push(Item::Line);
            }
            o.push(sub("喂它", food::NAMES.iter().enumerate().map(|(i, n)| item(id::EAT + i as u32, n)).collect()));
            let best = |name: &str, n: u32, of: &str| if n > 0 { format!("{name}（最多 {n} {of}）") } else { name.to_string() };
            // All that is for fun in one place, and whoever does not want to choose leaves that to it; what it learns something by in
            // another.
            let (lessons, games): (Vec<_>, Vec<_>) = DEEDS.iter().zip(&self.memory.deeds).enumerate().filter(|(_, (d, _))| d.name != school::DEED.name).map(|(i, (d, p))| {
                (d.lesson, item(id::DO + i as u32, &format!("{}{}", d.menu, (d.far)(p))))
            }).partition(|q| q.0);
            let mut play = vec![item(id::ANY, "随便，你挑"), Item::Line, item(id::ROPE, &best("跳绳", self.memory.rope_best, "下")), item(id::CATCH, &best("接零食", self.memory.catch_best, "个"))];
            play.extend(games.into_iter().map(|q| q.1));
            o.push(sub("一起玩", play));
            let mut learn: Vec<Item> = lessons.into_iter().map(|q| q.1).collect();
            if let Some(k) = DEEDS.iter().position(|d| d.name == school::DEED.name) {
                learn.push(item(id::DO + k as u32, &format!("{}{}", school::DEED.menu, school::line(&self.memory.grow, today(self.now)))));
                if skill::learned(self) {
                    learn.push(item(id::SHOW_OFF, "露一手"));
                }
            }
            o.push(sub("学本事", learn));
            o.push(self.drawer(asleep));
            let town = self.town();
            if !town.is_empty() {
                o.push(sub("串门", town));
            }
            if !asleep {
                let mut rest = vec![item(id::BED, if late { "哄它睡" } else { "哄它睡一会儿" }), self.signs()];
                if self.brooding().is_none() {
                    rest.push(sub("安静陪着", vec![item(id::QUIET, "半小时"), item(id::QUIET + 1, "一小时"), item(id::QUIET + 2, "今天都安静")]));
                }
                o.push(sub("歇会儿", rest));
            }
        }
        if !egg {
            o.push(Item::Line);
        }
        let pick = |base: u32, names: &[&str], now: usize| names.iter().enumerate().map(|(i, t)| choice(base + i as u32, t, i == now)).collect::<Vec<_>>();
        let times = |base: u32, all: &[u32], now: u32| all.iter().enumerate().map(|(i, &m)| choice(base + i as u32, &clock(m), m == now)).collect::<Vec<_>>();
        let loud = if !s.sound || s.volume <= 0.0 { 0 } else if s.volume < 0.7 { 1 } else { 2 };
        let mut later = if away { vec![item(id::RETURN, "假装它该到家了")] } else { vec![item(id::HOURS, "假装三小时没理它"), item(id::DAYS, "假装三天没理它")] };
        later.extend([item(id::EVENING, "假装天黑了"), item(id::MORNING, "假装天亮了")]);
        if !away {
            later.push(item(id::EVE, "假装要跨年了"));
            if body::READY {
                later.extend([item(id::SMALL, "看它小时候"), item(id::HALF, "看它半大时")]);
            }
            if later::READY {
                later.push(item(id::AHEAD, "看它一年以后"));
            }
        }
        if self.skew != 0.0 {
            later.extend([Item::Line, item(id::NOW, "回到现在")]);
        }
        let mut set = vec![
            sub("大小", pick(id::SIZE, &["小", "中", "大"], s.size as usize)),
            sub("声音", pick(id::LOUD, &["静音", "轻声", "正常"], loud)),
            sub("几点睡", times(id::BEDS, &BEDS, s.bed)),
            sub("几点起", times(id::WAKES, &WAKES, s.wake)),
            sub("黏人程度", pick(id::CLINGY, &["佛系", "普通", "黏人"], s.clingy as usize)),
            sub("嘴硬", pick(id::SASS, &["从不", "偶尔", "常常"], s.sass as usize)),
            Item::Line,
            choice(id::TALK, "偶尔说句话", s.talk),
            choice(id::ROAM, "自己溜达", s.roam),
            choice(id::AUTOSTART, "开机时叫我", s.autostart),
        ];
        if town::claws(self) {
            set.extend([choice(id::CLAW, "让我的 agent 叫它", s.claw), note("agent 会知道它在干嘛".into())]);
        }
        if !egg {
            set.extend([Item::Line, item(id::HELP, "怎么玩"), sub("时光机（试试看）", later)]);
        }
        o.push(sub("设置", set));
        // (At home these are in its drawer.)
        if away {
            o.extend(self.brought());
        }
        if egg {
            o.push(item(id::HELP, "怎么玩"));
        }
        o.push(Item::Line);
        // While it is away, what is hidden is its letter and its empty nest.
        o.push(if !self.hidden { item(id::HIDE, "隐藏") } else { item(id::SHOW, if away { "显示" } else { "叫它出来" }) });
        o.push(item(id::QUIT, "退出"));
        o
    }

    /// What it has brought home from its trips.
    fn brought(&self) -> Option<Item> {
        let mut all: Vec<Item> = Vec::new();
        for (i, n) in souvenir::NAMES.iter().enumerate() {
            match self.memory.souvenirs.iter().filter(|&&k| k as usize == i).count() {
                0 => {}
                1 => all.push(note(n.to_string())),
                k => all.push(note(format!("{n} ×{k}"))),
            }
        }
        (!all.is_empty()).then(|| sub("它带回来的", all))
    }

    /// How far it has come: two lines to read, then all that belongs to it. Asleep it does not dress.
    fn drawer(&self, asleep: bool) -> Item {
        let m = &self.memory;
        let days = m.days(self.now.unix);
        let [clever, strong, grand] = grow::traits(m);
        let mut all = vec![
            note(match m.grow.stage() {
                Stage::Fluff => format!("小毛球，第 {days} 天"),
                Stage::Lanky => format!("半大，第 {days} 天"),
                Stage::Grown => format!("{}，{days} 天", grow::NATURES[grow::nature(m)]),
            }),
            note(format!("学问{clever} 力气{strong} 派头{grand}")),
        ];
        let mut more = Vec::new();
        if !asleep {
            let on = m.wear as usize;
            let mut all: Vec<Item> = THINGS.iter().enumerate().map(|(i, t)| choice(id::WEAR + 1 + i as u32, t.menu, on == i + 1)).collect();
            all.extend([Item::Line, choice(id::WEAR, "什么都不戴", on == 0)]);
            more.push(sub("换装", all));
        }
        if nest::READY {
            let (goods, things) = (shop::lines(m), nest::lines(m));
            if !goods.is_empty() {
                let mut to: Vec<Item> = vec![note(format!("罐子里 {} 颗", m.grow.peas())), Item::Line];
                to.extend(goods.into_iter().map(|(k, text, on)| Item::Do { id: id::BUY + k as u32, text, on, ticked: false }));
                more.push(sub("小铺", to));
            }
            let mut to = vec![choice(id::NEST, "摆出来", m.grow.out)];
            if !things.is_empty() {
                to.push(Item::Line);
            }
            to.extend(things.into_iter().map(|(k, text, on)| choice(id::PUT + k as u32, &text, on)));
            more.push(sub("小窝", to));
        }
        if notebook::READY {
            more.extend([item(id::BOOK, "翻它的小本子"), item(id::ALBUM, "看照片"), item(id::CARD, "复制它的名片")]);
        }
        more.extend(self.brought());
        if !more.is_empty() {
            all.push(Item::Line);
            all.extend(more);
        }
        sub("它的抽屉", all)
    }

    /// Its plate, its guests, and what goes to and fro: as much of that as there is.
    fn town(&self) -> Vec<Item> {
        let t = &self.memory.town;
        let plate = t.door > 0;
        let mut all = vec![choice(id::PLATE, "挂门牌", t.open)];
        if plate {
            all.push(item(id::NAME, "换个名字"));
        }
        all.push(item(id::KNOCK, "喊邻居来"));
        if self.doing() == visit::NAME {
            all.push(item(id::HOME, "送客"));
        }
        if plate {
            all.push(item(id::SEND, "叫它去串门"));
        }
        if self.slip.is_some() {
            all.push(item(id::REPLY, "抄回条"));
        }
        if plate {
            all.push(item(id::GUESTS, "翻来客本"));
        }
        all.retain(|i| matches!(i, Item::Do { id, .. } if town::ready(*id)));
        if town::ready(id::GUEST) && !t.guests.is_empty() {
            let mut them = vec![note("打勾就是不接他了".into())];
            them.extend((id::GUEST..=id::LAST_GUEST).zip(t.guests.iter().rev()).map(|(id, g)| choice(id, &words::name(g.name), t.shut.contains(&g.door))));
            all.push(sub("不接谁", them));
        }
        all
    }

    /// What it would like to play: anything but a lesson, and not what they have done last.
    fn any(&mut self) -> Wish {
        let last = self.memory.deeds.iter().map(|d| d.last).fold(0.0, f64::max);
        let mut all: Vec<Wish> = DEEDS.iter().zip(&self.memory.deeds).enumerate().filter(|(_, (d, p))| !d.lesson && d.name != school::DEED.name && (p.last <= 0.0 || p.last < last)).map(|(i, _)| Wish::Do(i as u8)).collect();
        all.extend([Wish::Rope, Wish::Catch]);
        *self.rng.pick(&all)
    }

    /// What it can hold up for people.
    fn signs(&self) -> Item {
        let up = self.sign.as_ref().filter(|s| s.stays()).map(|s| s.text());
        let mut all: Vec<Item> = sign::TEXTS.iter().take(sign::CHOICES).enumerate().map(|(i, t)| choice(id::SIGN + i as u32, &t.replace('\n', "，"), up == Some(i))).collect();
        // The one for the new year comes first of those that are for fun, as long as people say that; or as long as it holds it.
        let year = all.remove(sign::NEW_YEAR);
        if up == Some(sign::NEW_YEAR) || crate::lines::new_year(self.now).is_some() {
            all.insert(sign::LEAVING, year);
        }
        all.insert(sign::LEAVING, Item::Line);
        all.push(Item::Line);
        if up.is_some() {
            all.push(item(id::SIGN_DOWN, "把牌子收起来"));
        }
        all.push(item(id::COPY, "复制成图片"));
        sub("举个牌", all)
    }

    /// The menu is closed again, whatever was chosen: a game that waited goes on by itself. (If nobody says so, it
    /// waits for a press.)
    pub fn menu_closed(&mut self) {
        self.brain.menu = 0.0;
        self.reads.end();
        self.touches.push(Touch::Back);
    }

    /// A line of the menu was chosen. What only the program around us can do comes out of `asks`.
    pub fn command(&mut self, id: u32) {
        self.alone = 0.0;
        self.chose();
        let nth = |base: u32, n: usize| (base..base + n as u32).contains(&id).then(|| (id - base) as usize);
        let turns = (id::HOURS..=id::EVE).contains(&id) || (id::SMALL..=id::HALF).contains(&id) && body::READY || id == id::AHEAD && later::READY;
        if self.unborn() && turns {
            return;
        }
        let away = self.gone().is_some();
        // Another hour is there to be looked at: no game and no meal goes on through that, nor whatever else people have asked for.
        // (Its bed knows what to do, and a sign stays up. On its way home it first arrives and tells them that it is back.)
        let greets = matches!(self.doing(), "back" | "give") && trip::greets(self);
        if turns && !away && !greets && !self.held() && !self.holds() && self.busy() && self.doing() != "sleep" {
            self.play(Box::new(Idle::default()), 0.35);
        }
        let claws = town::claws(self);
        let s = &mut self.settings;
        match id {
            id::HIDE => return self.wish(Wish::Hide),
            id::SHOW => return self.wish(Wish::Show),
            id::QUIT => return self.wish(Wish::Quit),
            id::CALL => return self.wish(Wish::Call),
            id::SNACK => return self.wish(Wish::Snack),
            id::LAMP => return self.wish(Wish::Lamp),
            id::SIT => return self.wish(Wish::Sit),
            id::BED => return self.wish(Wish::Bed),
            id::UP => return self.wish(Wish::Up),
            id::ROPE => return self.wish(Wish::Rope),
            id::CATCH => return self.wish(Wish::Catch),
            id::ANY => {
                let w = self.any();
                return self.wish(w);
            }
            id::ENOUGH => return self.wish(Wish::Enough),
            id::HELP => return self.ask(Ask::Help),
            id::SIGN_DOWN => return self.wish(Wish::SignDown),
            // At once: a page may use the clipboard only while people click on it.
            id::COPY if !away => return self.ask(Ask::Copy),
            id::COPY => return self.wish(Wish::Copy),
            id::HOURS => return self.jump(3.0 * 3600.0, true),
            id::DAYS => {
                self.jump(72.0 * 3600.0, false);
                self.memory.quiet = 0.0;
                // In the evening and at night it does not go away: then it is the next morning.
                if gloom::late(&self.settings, &self.now) {
                    self.jump(((self.settings.wake + 1440 - self.now.minutes()) % 1440) as f64 * 60.0, false);
                }
                self.mood.forsake(self.now);
                return self.grounded(Box::new(gloom::Gloom::new()));
            }
            id::RETURN => {
                let left = self.gone().unwrap_or(0.0);
                return self.jump(left + 1.0, false);
            }
            id::EVENING | id::MORNING => {
                let to = if id == id::EVENING { s.bed } else { s.wake };
                let mut m = (to + 1440 - self.now.minutes()) % 1440;
                if m == 0 {
                    m = 1440;
                }
                self.jump(m as f64 * 60.0, false);
                if id == id::EVENING {
                    self.sent_to_bed();
                }
                return;
            }
            id::EVE => {
                self.jump(year::to_eve(self.now), false);
                // It has stayed up for that, in good spirits, and cannot wait to see what is under the last page.
                self.memory.quiet = 0.0;
                self.stay_up();
                if self.mood.band() <= Band::Sad {
                    self.mood.set(60.0);
                }
                self.brain.peek = 0.0;
                if self.gone().is_none() {
                    let a = Box::new(Idle::new(1.6));
                    // Its wings are free for that.
                    self.grounded(if self.holds() { Box::new(sign::Play::stow(Some(a), true)) } else { a });
                }
                return;
            }
            id::NOW => return self.present(),
            id::SMALL | id::HALF if turns && !away => return body::turns(self, (id - id::SMALL) as u8),
            id::AHEAD if turns && !away => return later::ahead(self),
            // (At once, like its picture.)
            id::CARD if !away && notebook::READY => {
                self.desk.card = true;
                return self.ask(Ask::Copy);
            }
            id::NEST if nest::READY => return nest::shows(self),
            id::TALK => s.talk = !s.talk,
            id::ROAM => s.roam = !s.roam,
            id::AUTOSTART => {
                s.autostart = !s.autostart;
                let on = s.autostart;
                self.memory.knows |= Memory::ASKED;
                self.ask(Ask::Autostart(on));
            }
            id::CLAW if claws => {
                self.settings.claw = !self.settings.claw;
                town::clawed(self);
            }
            id::TOWN..=id::LAST_GUEST => return town::command(self, id),
            _ => {
                if let Some(i) = nth(id::EAT, food::NAMES.len()) {
                    return self.wish(Wish::Eat(i as u8));
                } else if let Some(i) = nth(id::DO, DEEDS.len()) {
                    return self.wish(Wish::Do(i as u8));
                } else if let Some(i) = nth(id::PUT, 64).filter(|_| nest::READY) {
                    return nest::puts(self, i as u8);
                } else if grow::ready(id) {
                    return self.wish(Wish::Grow(id));
                } else if let Some(i) = nth(id::SIGN, sign::CHOICES) {
                    return self.wish(Wish::Sign(i as u8));
                } else if let Some(i) = nth(id::QUIET, 3) {
                    return self.wish(Wish::Quiet(i as u8));
                } else if let Some(i) = nth(id::WRITE, LETTERS.len()) {
                    return self.wish(Wish::Write(i as u8));
                } else if let Some(i) = nth(id::WEAR, 1 + THINGS.len()) {
                    return self.dress(i);
                } else if let Some(i) = nth(id::SIZE, 3) {
                    s.size = i as u8;
                } else if let Some(i) = nth(id::LOUD, 3) {
                    s.sound = i > 0;
                    if i > 0 {
                        s.volume = LOUD[i - 1];
                    }
                } else if let Some(i) = nth(id::CLINGY, 3) {
                    s.clingy = i as u8;
                } else if let Some(i) = nth(id::SASS, 3) {
                    s.sass = i as u8;
                } else if let Some(i) = nth(id::BEDS, BEDS.len()) {
                    s.bed = BEDS[i];
                } else if let Some(i) = nth(id::WAKES, WAKES.len()) {
                    s.wake = WAKES[i];
                } else {
                    return;
                }
            }
        }
        self.ask(Ask::Save);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pond::Trip;
    use crate::touch::Pointer;
    use crate::util::Now;

    fn all(items: &[Item], to: &mut Vec<u32>) {
        for i in items {
            match i {
                Item::Do { id, on, .. } if *on => to.push(*id),
                Item::Sub { items, .. } => {
                    assert!(!items.is_empty());
                    all(items, to)
                }
                _ => {}
            }
        }
    }

    fn texts(items: &[Item], to: &mut Vec<String>) {
        for i in items {
            match i {
                Item::Do { text, .. } => to.push(text.clone()),
                Item::Sub { text, items } => {
                    to.push(text.clone());
                    texts(items, to)
                }
                Item::Line => {}
            }
        }
    }

    #[test]
    fn its_words_are_few_and_right() {
        // Four in the afternoon in China, and eleven at night.
        let day = Now { unix: 1.8e9, hour: 16, month: 1, day: 15, weekday: 5, ..Now::default() };
        let night = day.later(7.0 * 3600.0);
        let mut all = Vec::new();
        for now in [day, night] {
            let late = now == night;
            let mut p = Pet::new(1, now);
            p.memory.born = 1.7e9;
            (p.memory.rope_best, p.memory.catch_best) = (1234, 1234);
            p.memory.souvenirs = (0..120).map(|i| i % souvenir::NAMES.len() as u8).collect();
            p.begin();
            // Getting up and lying down take their time.
            let wait = |p: &mut Pet, asleep: bool| {
                (0..3600).find(|_| {
                    p.tick(1.0 / 60.0, now);
                    p.asleep() == asleep
                });
                assert_eq!(p.asleep(), asleep);
            };
            p.command(if late { id::UP } else { id::HOURS });
            wait(&mut p, false);
            for _ in 0..900 {
                p.tick(1.0 / 60.0, now);
            }
            let mut see = |p: &mut Pet, words: &[&str]| {
                let mut t = Vec::new();
                texts(&p.menu(), &mut t);
                for w in words {
                    assert!(t.iter().any(|t| t == w), "{w}: {t:?}");
                }
                all.extend(t);
            };
            for level in [0.0, 10.0, 35.0, 65.0, 100.0] {
                p.mood.set(level);
                let feels = lines::feels(p.mood.band(), p.down(), None, p.now);
                see(&mut p, &[feels, "跳绳（最多 1234 下）", "接零食（最多 1234 个）", if late { "哄它睡" } else { "哄它睡一会儿" }]);
            }
            p.command(id::QUIET);
            p.tick(1.0 / 60.0, now);
            // By day the time machine has turned its clock on by three hours.
            let feels = lines::feels(p.mood.band(), p.down(), Some(Lately::Brooding), p.now);
            see(&mut p, &[feels, if late { "安静陪着，到 23:30" } else { "安静陪着，到 19:30" }]);
            p.command(id::BED);
            wait(&mut p, true);
            let feels = lines::feels(p.mood.band(), p.down(), Some(Lately::Asleep), p.now);
            see(&mut p, &[feels, if late { "叫醒它（陪你 20 分钟）" } else { "叫醒它" }, "喂它", "一起玩"]);
            p.memory.trip = Some(Trip::new(p.now.unix, false));
            see(&mut p, &["在芦苇塘，约 60 分钟后回", "隐藏"]);
            p.hidden = true;
            see(&mut p, &["显示"]);
        }
        for t in all {
            assert!(t.chars().count() <= 14, "{t}");
        }
    }

    /// The line below its mood is about what people see meanwhile: it eats, plays, goes to bed or gets up, or gives one of its
    /// little films. What it says when it only stands about would be wrong then, at whatever hour.
    #[test]
    fn it_says_what_is_to_be_seen() {
        let day = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let on = |p: &mut Pet| p.tick(1.0 / 60.0, p.now.later(1.0 / 60.0));
        // What it says in the quarters of this hour and the next ones, if it does this until then.
        let says = |p: &mut Pet| {
            let now = p.now;
            let all: Vec<_> = (0..12).map(|i| {
                p.now = Now { unix: now.unix + 900.0 * i as f64, ..now };
                let mut t = Vec::new();
                texts(&p.menu(), &mut t);
                p.menu_closed();
                (t[1].clone(), lines::feels(p.mood.band(), p.down(), None, p.now))
            }).collect();
            p.now = now;
            all
        };
        let mut wrong = Vec::new();
        let mut look = |what: &str, begin: &dyn Fn(&mut Pet), there: &dyn Fn(&Pet) -> bool| {
            let mut p = Pet::new(1, day);
            (p.memory.born, p.memory.jumps) = (1.7e9, 100);
            p.begin();
            (0..120).for_each(|_| on(&mut p));
            p.mood.set(70.0);
            begin(&mut p);
            let t = (0..3600).find(|_| {
                on(&mut p);
                there(&p)
            });
            assert!(t.is_some(), "{what}: it does {}", p.doing());
            let said = says(&mut p);
            let mut few: Vec<_> = said.iter().map(|s| s.0.clone()).collect();
            few.sort();
            few.dedup();
            if said.iter().any(|(t, idle)| t == idle) || few.len() < 2 {
                wrong.push(format!("{what}: {few:?}"));
            }
        };
        let menu = |id: u32| move |p: &mut Pet| p.command(id);
        look("it chews", &menu(id::EAT), &|p| p.doing() == "feed" && p.act.mute());
        look("food hangs before it", &menu(id::EAT), &|p| p.doing() == "feed");
        look("it stands on the stage with the rope", &menu(id::ROPE), &|p| p.act.space());
        // (Of what it has won it speaks in the middle of a game as it does after that.)
        look("it has jumped", &|p| {
            p.command(id::ROPE);
            for i in 0..600 {
                on(p);
                if p.act.space() && i % 40 == 0 {
                    p.pointer(Pointer::Key);
                }
            }
        }, &|p| p.act.busy() && p.lately() == Some(Lately::Played(true)));
        look("it waits for snacks to fall", &menu(id::CATCH), &|p| p.doing() == "catch" && p.act.written()[0] != "");
        look("it goes to bed", &menu(id::BED), &|p| p.doing() == "sleep");
        look("it gets up", &|p| {
            p.command(id::BED);
            (0..3600).find(|_| {
                on(p);
                p.asleep()
            });
            p.command(id::UP);
        }, &|p| p.doing() == "sleep" && !p.asleep());
        for name in ["butterfly", "book", "cocoa", "bubbles", "window", "snow", "flower", "fly", "fish", "rope"] {
            let begin = |p: &mut Pet| p.play(crate::acts::by_name("big", name).unwrap(), 0.3);
            look(name, &begin, &|p| p.doing() != "idle");
        }
        look("it walks", &|p| p.play(crate::acts::by_name("walk", "3").unwrap(), 0.3), &|p| p.doing() == "walk");
        for (what, name) in [("it gives them a present", "give"), ("they are friends again", "madeup")] {
            look(what, &|p| p.play(crate::acts::by_name(name, "").unwrap(), 0.3), &|p| p.doing() == name);
        }
        look("its egg opens", &|p| {
            p.command(id::QUIET);
            (0..900).for_each(|_| on(p));
            p.memory.quiet = p.now.unix + 1.0;
        }, &|p| p.doing() == "brood" && p.brooding().is_none());
        // It feels very low, but not in the middle of a game.
        look("it has caught something, and was sad", &|p| {
            p.mood.set(10.0);
            p.play(crate::acts::by_name("catch", "itself").unwrap(), 0.3);
        }, &|p| p.memory.catch_best > 0);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn an_egg_can_only_be_waited_for() {
        let mut p = Pet::new(1, Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() });
        p.begin();
        let (mut ids, mut t) = (Vec::new(), Vec::new());
        all(&p.menu(), &mut ids);
        texts(&p.menu(), &mut t);
        assert_eq!(t[0], p.how());
        for no in [id::EAT, id::ROPE, id::CATCH, id::BED, id::HOURS, id::DAYS, id::EVENING] {
            assert!(!ids.contains(&no), "{no}: {t:?}");
        }
        for yes in [id::SIZE + 1, id::LOUD + 1, id::HELP, id::HIDE, id::QUIT] {
            assert!(ids.contains(&yes) || yes == id::SIZE + 1, "{yes}: {t:?}");
        }
        p.command(id::DAYS);
        assert_eq!((p.doing(), p.skew), ("egg", 0.0));
    }

    #[test]
    fn every_line_has_its_own_number_and_does_something_safe() {
        let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(1, now);
        p.memory.born = 1.7e9;
        p.memory.souvenirs = vec![0, 1, 1];
        p.begin();
        let mut ids = Vec::new();
        all(&p.menu(), &mut ids);
        let mut once = ids.clone();
        once.sort();
        once.dedup();
        assert_eq!(once.len(), ids.len());
        for id in ids {
            p.command(id);
            for _ in 0..120 {
                p.tick(1.0 / 60.0, now);
            }
            p.menu();
        }
        p.command(id::NOW);
        assert_eq!(p.skew, 0.0);
        assert_eq!(p.now.hour, 15);
    }
}
