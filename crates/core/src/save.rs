//! What is kept from one day to the next: lines of `name value`. Unknown lines are passed over, missing ones are fine,
//! and a value that cannot be is as good as missing: whatever has happened to the file, the duck lives.
use crate::acts::together;
use crate::grow::{self, Grow, Moment, Page};
use crate::mood::{SMALL, WAIT};
use crate::pet::{Pet, Settings};
use crate::pond::{Trip, LETTERS};

/// What `Memory::leave` is called there.
const LEAVE: [&str; 2] = ["leave.bath", "leave.gym"];

/// The least and the most that can stand in a line.
fn range(k: &str) -> (f64, f64) {
    match k {
        "size" | "clingy" | "sass" => (0.0, 2.0),
        "sound" | "volume" | "roam" | "talk" | "autostart" | "claw" | "kind" | "trip.snack" | "trip.lamp" | "balk.balked" | "balk.cut" => (0.0, 1.0),
        "bed" | "wake" => (0.0, 1439.0),
        "x" | "y" => (-1e6, 1e6),
        "mood" => (0.0, 100.0),
        "seen" | "since" => (0.0, 48.0),
        "cold" | "snub" | "trip.calls" | "trip.missed" | "trip.letters" | "souvenir" | "gift" | "knows" | "wilted" | "balk.times" | "rare" => (0.0, 255.0),
        "mend" => (-1.0, 63.0),
        "edge" => (-1.0, 1.0),
        "wear" => (0.0, crate::dress::THINGS.len() as f64),
        "lag" => (0.0, 200.0),
        "day" | "record" | "greeted" | "torn" | "hellos" | "today" | "found" | "balk.day" => (0.0, 1e6),
        _ if k.starts_with("on.") || k.starts_with("tale.") => (0.0, 1e6),
        // Best of one game: a number nobody can reach would stand there for ever.
        "rope" | "catch" => (0.0, 1e5),
        "meals" | "touched" | "jumps" | "trips" | "pinches" | "balk.asked" | "balk.waits" => (0.0, 1e9),
        "small.worth" => (0.0, SMALL as f64),
        "trip.total" => (1.0, 3600.0),
        "trip.letter" => (0.0, LETTERS.len() as f64 - 1.0),
        "trip.marks" => (0.0, 15.0),
        "grow.id" => (1.0, ((1u64 << 50) - 1) as f64),
        "grow" | "grow.young" | "grow.owes" | "nest" => (0.0, 1.0),
        "grow.stage" => (0.0, 2.0),
        "grow.got" => (0.0, 7.0),
        "grow.did" => (0.0, u32::MAX as f64),
        "grow.day" | "grow.up" | "grow.days" | "class.day" | "ail.day" => (0.0, 1e6),
        "pea.made" | "pea.spent" => (0.0, 1e9),
        "pea.today" => (0.0, grow::PEAS as f64),
        "own" | "set" => (0.0, 63.0),
        "class" => (0.0, 12.0),
        "ail" => (1.0, 3.0),
        "page" | "moment" => (1.0, 1e13),
        "leave.bath" | "leave.gym" => (0.0, 1e10),
        _ if ["did.", "far.", "step."].iter().any(|w| k.starts_with(w)) => (0.0, 1e9),
        // Unix seconds, up to the year 2286.
        _ => (0.0, 1e10),
    }
}

impl Pet {
    #[optimize(size)]
    pub fn save(&self) -> String {
        // What the time machine has tried out never happened.
        let (s, m) = (&self.settings, &self.real());
        let d = self.before.as_ref().map_or(&self.mood, |b| &b.mood);
        let mut o = String::from("gaga 1\n");
        let mut put = |k: &str, v: String| {
            o.push_str(k);
            o.push(' ');
            o.push_str(&v);
            o.push('\n');
        };
        put("size", s.size.to_string());
        put("sound", (s.sound as u8).to_string());
        put("volume", s.volume.to_string());
        put("bed", s.bed.to_string());
        put("wake", s.wake.to_string());
        put("roam", (s.roam as u8).to_string());
        put("talk", (s.talk as u8).to_string());
        put("autostart", (s.autostart as u8).to_string());
        put("clingy", s.clingy.to_string());
        put("sass", s.sass.to_string());
        // Where people have put it, not where it is on its little walk.
        put("x", self.home.x.to_string());
        put("y", self.home.y.to_string());
        put("mood", (d.level + d.due).min(100.0).to_string());
        put("last", (self.now.unix - self.skew).to_string());
        put("day", d.day.to_string());
        put("kind", (d.kind as u8).to_string());
        put("cold", d.cold.to_string());
        put("seen", d.seen.to_string());
        put("since", d.since.to_string());
        put("blue", d.blue.to_string());
        put("snub", d.snub.to_string());
        put("mend", d.mend.map_or(-1, i32::from).to_string());
        put("moody", d.moody.to_string());
        put("wilted", d.wilted.to_string());
        for (t, worth) in &d.small {
            put("small", t.to_string());
            put("small.worth", worth.to_string());
        }
        for t in &d.meals {
            put("meal", t.to_string());
        }
        for t in &d.games {
            put("game", t.to_string());
        }
        put("born", m.born.to_string());
        put("meals", m.meals.to_string());
        put("touched", m.touched.to_string());
        put("rope", m.rope_best.to_string());
        put("catch", m.catch_best.to_string());
        put("jumps", m.jumps.to_string());
        for (d, p) in together::DEEDS.iter().zip(&m.deeds).filter(|(_, p)| p.times > 0) {
            put(&format!("did.{}", d.name), p.times.to_string());
            put(&format!("far.{}", d.name), p.far.to_string());
            put(&format!("last.{}", d.name), p.last.to_string());
            put(&format!("step.{}", d.name), p.step.to_string());
            put(&format!("on.{}", d.name), p.day.to_string());
        }
        for (d, until) in m.mark.into_iter().chain(m.skin).filter_map(|(k, until)| Some((together::DEEDS.get(k)?, until))) {
            put(&format!("mark.{}", d.name), until.to_string());
        }
        if let Some((d, day)) = m.tale.and_then(|(k, day)| Some((together::DEEDS.get(k)?, day))) {
            put(&format!("tale.{}", d.name), day.to_string());
        }
        put("rare", m.rare.to_string());
        put("balk.asked", m.sulks.asked.to_string());
        put("balk.last", m.sulks.last.to_string());
        put("balk.day", m.sulks.day.to_string());
        put("balk.times", m.sulks.times.to_string());
        put("balk.waits", m.sulks.waits.to_string());
        put("balk.balked", (m.sulks.balked as u8).to_string());
        put("balk.told", m.sulks.told.to_string());
        put("balk.cut", (m.sulks.cut as u8).to_string());
        put("balk.meek", m.sulks.meek.to_string());
        for (k, t) in LEAVE.iter().zip(m.leave).filter(|(_, t)| *t > 0.0) {
            put(k, t.to_string());
        }
        put("lag", m.lag.to_string());
        put("record", m.record.to_string());
        put("trips", m.trips.to_string());
        put("home", m.home.to_string());
        if let Some(t) = &m.trip {
            put("trip", t.from.to_string());
            put("trip.until", t.until.to_string());
            put("trip.total", t.total.to_string());
            put("trip.calls", t.calls.to_string());
            put("trip.missed", t.missed.to_string());
            put("trip.called", t.called.to_string());
            put("trip.letters", t.letters.to_string());
            put("trip.letter", t.letter.to_string());
            put("trip.answer", t.answer.to_string());
            put("trip.snack", (t.snack as u8).to_string());
            put("trip.lamp", (t.lamp as u8).to_string());
            put("trip.marks", t.marks.to_string());
        }
        put("greeted", m.greeted.to_string());
        put("hellos", m.hellos.to_string());
        put("torn", m.torn.to_string());
        put("knows", m.knows.to_string());
        put("quiet", m.quiet.to_string());
        put("edge", m.edge.to_string());
        put("today", m.today.to_string());
        put("pinches", m.pinches.to_string());
        put("found", m.found.to_string());
        if m.wear > 0 {
            put("wear", m.wear.to_string());
        }
        let g = &m.grow;
        put("grow", "1".into());
        if g.id > 0 {
            put("grow.id", g.id.to_string());
        }
        put("grow.young", (g.young as u8).to_string());
        put("grow.up", g.up.to_string());
        put("grow.stage", g.stage.to_string());
        put("grow.day", g.day.to_string());
        put("grow.got", g.got.to_string());
        put("grow.did", g.did.to_string());
        put("grow.days", g.days.to_string());
        put("grow.owes", (g.owes as u8).to_string());
        put("pea.made", g.made.to_string());
        put("pea.spent", g.spent.to_string());
        put("pea.today", g.today.to_string());
        for k in &g.own {
            put("own", k.to_string());
        }
        for k in &g.set {
            put("set", k.to_string());
        }
        put("nest", (g.out as u8).to_string());
        put("class", g.class.to_string());
        put("class.day", g.class_day.to_string());
        if let Some((what, until)) = g.ail {
            put("ail", what.to_string());
            put("ail.until", until.to_string());
        }
        put("ail.day", g.ail_day.to_string());
        for q in &g.pages {
            put("page", (q.day as u64 * 10_000_000 + q.what as u64 * 10_000 + q.n as u64).to_string());
        }
        for q in &g.moments {
            put("moment", (q.day as u64 * 1_000_000 + q.kind as u64 * 1000 + q.wear as u64 * 10 + q.stage as u64).to_string());
        }
        for v in &m.souvenirs {
            put("souvenir", v.to_string());
        }
        if let Some(k) = m.gift {
            put("gift", k.to_string());
        }
        // (Whoever goes back to a version without that finds it switched off here again afterwards.)
        if s.claw {
            put("claw", "1".into());
        }
        for (k, all) in g.rows().into_iter().chain(m.town.rows()) {
            put(k, all.iter().map(u32::to_string).collect::<Vec<_>>().join(" "));
        }
        for line in &m.grow.spare {
            o.push_str(line);
            o.push('\n');
        }
        o
    }

    /// Takes over what `save` wrote. Nonsense is ignored line by line. Then call `begin`: only that knows the time.
    #[optimize(size)]
    pub fn load(&mut self, text: &str) {
        self.memory.souvenirs.clear();
        (self.memory.deeds, self.memory.mark, self.memory.skin, self.memory.tale, self.memory.sulks) = Default::default();
        self.memory.leave = [0.0; 2];
        self.memory.trip = None;
        self.memory.gift = None;
        self.memory.wear = 0;
        (self.memory.grow, self.memory.town) = Default::default();
        self.settings.claw = false;
        let mut grown = false;
        self.mood.small.clear();
        self.mood.meals.clear();
        self.mood.games.clear();
        // The last line has no end: it was cut off, and its number may be half a number.
        let whole = text.rfind('\n').map_or("", |end| &text[..end]);
        for line in whole.lines() {
            if line.starts_with("x.") {
                self.spares(line);
                continue;
            }
            let Some((k, v)) = line.split_once(' ') else { continue };
            let Ok(n) = v.trim().parse::<f64>() else { continue };
            let (low, high) = range(k);
            if !(low..=high).contains(&n) {
                continue;
            }
            let s = &mut self.settings;
            let m = &mut self.memory;
            macro_rules! trip {
                ($t:ident => $e:expr) => { if let Some($t) = &mut m.trip { $e } };
            }
            match k {
                "size" => s.size = n as u8,
                "sound" => s.sound = n != 0.0,
                "volume" => s.volume = n as f32,
                "bed" => s.bed = n as u32,
                "wake" => s.wake = n as u32,
                "roam" => s.roam = n != 0.0,
                "talk" => s.talk = n != 0.0,
                "autostart" => s.autostart = n != 0.0,
                "claw" => s.claw = n != 0.0,
                "clingy" => s.clingy = n as u8,
                "sass" => s.sass = n as u8,
                "x" => self.spot.x = n as f32,
                "y" => self.spot.y = n as f32,
                "mood" => self.mood.level = n as f32,
                "last" => self.mood.last = n,
                "day" => self.mood.day = n as u32,
                "kind" => self.mood.kind = n != 0.0,
                "cold" => self.mood.cold = n as u8,
                "seen" => self.mood.seen = n as f32,
                "since" => self.mood.since = n as f32,
                "blue" => self.mood.blue = n.min(WAIT),
                "snub" => self.mood.snub = n as u8,
                "mend" => self.mood.mend = (n >= 0.0).then_some(n as u8),
                "moody" => self.mood.moody = n,
                "wilted" => self.mood.wilted = n as u8,
                "small" if self.mood.small.len() < 50 => self.mood.small.push((n, 0.0)),
                "small.worth" => self.mood.small.last_mut().map_or((), |q| q.1 = n as f32),
                "meal" if self.mood.meals.len() < 50 => self.mood.meals.push(n),
                "game" if self.mood.games.len() < 50 => self.mood.games.push(n),
                "born" => m.born = n,
                "wear" => m.wear = n as u8,
                "meals" => m.meals = n as u32,
                "touched" => m.touched = n as u32,
                "rope" => m.rope_best = n as u32,
                "catch" => m.catch_best = n as u32,
                "jumps" => m.jumps = n as u32,
                "lag" => m.lag = n as f32,
                "record" => m.record = n as u32,
                "trips" => m.trips = n as u32,
                "home" => m.home = n,
                "trip" => m.trip = Some(Trip::new(n, false)),
                "trip.until" => trip!(t => t.until = n),
                "trip.total" => trip!(t => t.total = n),
                "trip.calls" => trip!(t => t.calls = n as u8),
                "trip.missed" => trip!(t => t.missed = n as u8),
                "trip.called" => trip!(t => t.called = n),
                "trip.letters" => trip!(t => t.letters = n as u8),
                "trip.letter" => trip!(t => t.letter = n as u8),
                "trip.answer" => trip!(t => t.answer = n),
                "trip.snack" => trip!(t => t.snack = n != 0.0),
                "trip.lamp" => trip!(t => t.lamp = n != 0.0),
                "trip.marks" => trip!(t => t.marks = n as u8),
                "greeted" => m.greeted = n as u32,
                "hellos" => m.hellos = n as u32,
                "torn" => m.torn = n as u32,
                "souvenir" if m.souvenirs.len() < 200 => m.souvenirs.push(n as u8),
                "gift" => m.gift = Some(n as u8),
                "knows" => m.knows = n as u8,
                "quiet" => m.quiet = n,
                "edge" => m.edge = n as i8,
                "today" => m.today = n as u32,
                "pinches" => m.pinches = n as u32,
                "found" => m.found = n as u32,
                "rare" => m.rare = n as u32,
                "balk.asked" => m.sulks.asked = n as u32,
                "balk.last" => m.sulks.last = n,
                "balk.day" => m.sulks.day = n as u32,
                "balk.times" => m.sulks.times = n as u32,
                "balk.waits" => m.sulks.waits = n as u32,
                "balk.balked" => m.sulks.balked = n > 0.0,
                "balk.told" => m.sulks.told = n,
                "balk.cut" => m.sulks.cut = n > 0.0,
                "balk.meek" => m.sulks.meek = n,
                "leave.bath" => m.leave[0] = n,
                "leave.gym" => m.leave[1] = n,
                "grow" => grown = true,
                "grow.id" => m.grow.id = n as u64,
                "grow.young" => m.grow.young = n > 0.0,
                "grow.up" => m.grow.up = n as u32,
                "grow.stage" => m.grow.stage = n as u8,
                "grow.day" => m.grow.day = n as u32,
                "grow.got" => m.grow.got = n as u8,
                "grow.did" => m.grow.did = n as u32,
                "grow.days" => m.grow.days = n as u32,
                "grow.owes" => m.grow.owes = n > 0.0,
                "pea.made" => m.grow.made = n as u32,
                "pea.spent" => m.grow.spent = n as u32,
                "pea.today" => m.grow.today = n as u8,
                "own" => m.grow.gain(n as u8),
                "set" if m.grow.set.len() <= grow::SHOWN && !m.grow.set.contains(&(n as u8)) => m.grow.set.push(n as u8),
                "nest" => m.grow.out = n > 0.0,
                "class" => m.grow.class = n as u8,
                "class.day" => m.grow.class_day = n as u32,
                // (Without the line that follows it, it has nothing.)
                "ail" => m.grow.ail = Some((n as u8, 0.0)),
                "ail.until" => m.grow.ail = m.grow.ail.map(|a| (a.0, n)),
                "ail.day" => m.grow.ail_day = n as u32,
                "page" if m.grow.pages.len() < grow::PAGES => {
                    let n = n as u64;
                    m.grow.pages.push(Page { day: (n / 10_000_000) as u32, what: (n / 10_000 % 1000) as u16, n: (n % 10_000) as u16 });
                }
                "moment" if m.grow.moments.len() < grow::MOMENTS => {
                    let n = n as u64;
                    m.grow.moments.push(Moment { day: (n / 1_000_000) as u32, kind: (n / 1000 % 1000) as u16, wear: (n / 10 % 100) as u8, stage: (n % 10) as u8 });
                }
                _ => {
                    // (Of something they could do together in another version nothing is kept.)
                    let Some((what, Some(i))) = k.split_once('.').map(|(what, name)| (what, together::find(name))) else { continue };
                    let p = &mut m.deeds[i];
                    match what {
                        "did" => p.times = n as u32,
                        "far" => p.far = n as u32,
                        "last" => p.last = n,
                        "step" => p.step = n as u32,
                        "on" => p.day = n as u32,
                        "mark" => *m.left(i) = Some((i, n)),
                        "tale" => m.tale = Some((i, n as u32)),
                        _ => {}
                    }
                }
            }
        }
        if !grown {
            // From before there was any of that.
            let g = std::mem::take(&mut self.memory.grow);
            self.memory.grow = Grow { temper: g.temper, told: g.told, late: g.late, came: g.came, spare: g.spare, ..Grow::of_old(&self.memory) };
        }
        let g = &mut self.memory.grow;
        g.ail = g.ail.filter(|a| a.1 > 0.0);
        g.pages.sort_by_key(|q| q.day);
        g.pages.dedup_by_key(|q| q.day);
        // Nights nobody can choose in the menu: it would sleep all day, or never.
        let s = &mut self.settings;
        if !(300..=810).contains(&((s.wake + 1440 - s.bed) % 1440)) {
            let d = Settings::default();
            (s.bed, s.wake) = (d.bed, d.wake);
        }
    }
    /// A line that begins with "x.": a name, and whole numbers. Those that we know go where they belong, or nowhere, if anything is wrong
    /// with them; the others have been written by a later version, and are kept for that as they are.
    fn spares(&mut self, line: &str) {
        if line.len() > grow::SPARE.1 {
            return;
        }
        let mut words = line.split(' ');
        let name = words.next().unwrap_or_default();
        let whole = |w: &str| w.parse::<u32>().ok().filter(|_| w.bytes().all(|c| c.is_ascii_digit()));
        // (None of ours has as many as that: so one that cannot be read has a wrong number of them.)
        let n = words.map(whole).collect::<Option<Vec<u32>>>().unwrap_or_else(|| vec![0; 99]);
        let m = &mut self.memory;
        if !m.grow.takes(name, &n) && !m.town.takes(name, &n) && m.grow.spare.len() < grow::SPARE.0 {
            m.grow.spare.push(line.into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Now;

    #[test]
    fn what_was_kept_comes_back() {
        let now = Now { unix: 1.8e9, hour: 9, ..Now::default() };
        let mut a = Pet::new(1, now);
        a.settings.size = 2;
        a.settings.talk = false;
        a.mood.level = 41.0;
        a.memory.born = 1.7e9;
        a.memory.rope_best = 37;
        a.memory.souvenirs = vec![3, 1, 3];
        a.memory.gift = Some(5);
        a.memory.trip = Some(Trip { calls: 2, lamp: true, marks: 9, ..Trip::new(now.unix - 60.0, false) });
        (a.mood.cold, a.mood.since, a.mood.mend) = (2, 1.5, Some(5));
        let mut b = Pet::new(2, now);
        b.load(&a.save());
        assert_eq!(a.settings, b.settings);
        assert_eq!(a.memory, b.memory);
        assert_eq!(b.mood.level, 41.0);
    }

    /// Pinched and stroked for all that ten minutes are worth, and started again: that is no way to get more. After those ten
    /// minutes there is more.
    #[test]
    fn what_was_done_for_it_a_minute_ago_still_counts() {
        use crate::mood::Care;
        let now = Now { unix: 1.8e9, hour: 9, ..Now::default() };
        let mut p = Pet::new(1, now);
        let all = |p: &mut Pet, now: Now| (0..12).map(|_| p.mood.care(Care::Rub, now)).sum::<f32>();
        assert_eq!(all(&mut p, now), SMALL);
        let kept = p.save();
        // As an older one has written it.
        let old = kept.lines().filter(|l| !l.starts_with("small")).map(|l| format!("{l}\n")).collect::<String>();
        // So many seconds later on the clock it can get so many points, and so many after a while more. (Set back or ahead, it is as
        // if no time had gone by, or a day: never does it get nothing for good.)
        for (what, file, gone, gets, later) in [
            ("a minute later", &kept, 60.0, 0.0, SMALL),
            ("nine minutes later", &kept, 540.0, 0.0, SMALL),
            ("eleven minutes later", &kept, 660.0, SMALL, 0.0),
            ("set back by a year", &kept, -3.2e7, 0.0, SMALL),
            ("set back by a minute", &kept, -60.0, 0.0, SMALL),
            ("a year on", &kept, 3.2e7, SMALL, 0.0),
            ("written by an older one", &old, 60.0, SMALL, 0.0),
        ] {
            let then = now.later(gone);
            let mut q = Pet::new(2, then);
            q.load(file);
            q.begin();
            assert_eq!(all(&mut q, then), gets, "{what}");
            // Ten minutes after that; or five, where it has just got all.
            assert_eq!(all(&mut q, then.later(if later > 0.0 { 601.0 } else { 300.0 })), later, "{what}, and later");
        }
        // Set to another year while it runs, saved there, and put right again.
        p.now = now.later(3.2e7);
        p.mood.last = p.now.unix;
        assert_eq!(all(&mut p, now.later(3.2e7)), SMALL);
        let kept = p.save();
        for back in [0.0, 60.0] {
            let then = now.later(back);
            let mut q = Pet::new(2, then);
            q.load(&kept);
            q.begin();
            all(&mut q, then);
            assert_eq!(all(&mut q, then.later(601.0)), SMALL);
        }
    }

    #[test]
    fn a_broken_file_does_no_harm() {
        let mut p = Pet::new(1, Now::default());
        p.load("gaga 1\nsize nine\nmood NaN\nvolume 7\nx\n\u{0}\u{0}\nsize 99999\nbed -5\n");
        assert!(p.settings.size <= 2 && p.settings.volume <= 1.0 && p.mood.level.is_finite());
    }
}
