//! It talks back. Asked to do something it lets people know that it will not, and then it does it. They can see from the first moment on
//! that it has heard them, and before it is over that it will: its feet or its tail give it away. It has a will of its own, it is not
//! deaf, and it is never in their way: they do not have to ask twice, and whoever does not want to wait clicks once more.
//!
//! When it does that is decided here and nowhere else (`due`). The numbers were thought up:
//! change them where people turn out to be different.
//!
//! Never for anything that people really need: to hide it, to quit, to call it, to send it to bed or wake it, for quiet company, for
//! settings, for a cross, for its sign. Those do not come by here.
use super::{work, DEEDS};
use crate::acts::idle::Idle;
use crate::acts::keys::{osc, wings};
use crate::acts::{gloom, Act, Ctx, Flow, Reach, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::lines::{self, Lately, Say};
use crate::memory::Sulks;
use crate::mien;
use crate::mood::today;
use crate::pet::{Ask, Means, Pet};
use crate::pose::Pose;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, glide, hold, part, smooth};
use glam::{Vec2, Vec3};

pub const NAME: &str = "balk";

const MINUTE: f64 = 60.0;
const DAY: f64 = 24.0 * 60.0 * MINUTE;
/// So often it does at once what they want before it talks back for the first time, and then it lets them wait: first they are to see it
/// do things, then they can tell what it is that it does not want. All of these things count together.
const PLAIN: u32 = 2;
/// How likely it is to talk back when it has done the last thing at once, and how many of those there are in a row at the most: for
/// people who like it as it comes that makes one time in three, for those who like it stubborn nearly every other time. Never twice in
/// a row, and never so evenly that somebody could count along.
const LIKELY: [f32; 2] = [0.456, 0.80];
const IN_A_ROW: [u32; 2] = [4, 3];
/// Of four times that it talks back it lets people wait so many times. The others it only says so.
const OF_FOUR: [usize; 2] = [2, 3];
/// How it has to feel: to say that it will not; and to let them wait for it besides. Sad, it is glad that somebody is there. So people
/// come to know that it is well when it is cheeky.
const SAYS: f32 = 20.0;
const DAWDLES: f32 = 50.0;
/// Minutes between one wait and the next, and how many there are on one day, for people who like it as it comes, and for those who
/// like it stubborn.
const PAUSE: [f64; 2] = [20.0, 10.0];
const A_DAY: [u32; 2] = [6, 12];
/// The first so many times they only want to see what it can do, one thing after the other: then no pause is too short.
const TRIES: u32 = 10;
/// Whoever has waited for it so many times knows how that goes: from the first number of times on it is quicker over, from the second
/// on so many times as quick.
const KNOWN: [u32; 2] = [4, 20];
const QUICK: f32 = 1.6;
/// They have clicked instead of waiting for it: for so many minutes it does everything at once. Twice in a row: for so many days it
/// leaves it at words.
const TOLD: f64 = 10.0;
const MEEK: f64 = 3.0;
/// No longer than that it lets them wait (seconds). Once in its life it is so much longer: the first time that it has the tub on its head
/// they need that to get there and knock (bath/aside.rs).
const LONGEST: f32 = 3.0;
pub(super) const ONCE: f32 = 1.5;
/// Out of its nest it first gets onto its feet, for so long: they would not come along with it if it turned round meanwhile.
const RISES: f32 = 0.30;
/// They are in its menu: as long as that is open it holds its breath. So long after it has been shut it says what there is to say, and
/// so long after that it goes. (Somebody who has left it open for so many seconds has forgotten what they wanted.)
const COUNTS: f32 = 0.14;
const COUNTED: f32 = 0.66;
const FORGOTTEN: f32 = 120.0;
/// For so many days a paper is good for that people have stamped for it (work/mod.rs): it need not wash, it need not lift anything.
const LEAVE: f64 = 3.0;
/// What the studio calls it when it shows them that.
const PAPER: &str = "paper";

/// A way to let them wait, whatever it is that they want. (One that needs the things of a deed belongs to that: `Deed::balks`.)
struct Way {
    /// What the studio calls it.
    name: &'static str,
    secs: f32,
    play: fn(&Balk, &mut Ctx),
    /// When it says that it will, and what.
    gives: f32,
    says: Say,
}
const WAYS: &[Way] = &[
    Way { name: "peeks", secs: 2.6, play: peeks, gives: 1.95, says: Say::Yields },
    Way { name: "deaf", secs: 2.6, play: deaf, gives: 1.95, says: Say::Yields },
    Way { name: "deflates", secs: 2.3, play: deflates, gives: BLOWN + 0.46, says: Say::Deflates },
];

/// A way to say that it will not, and to be on its way already: that costs people no time. It is seen on its face for so many
/// seconds, whatever it does meanwhile.
struct Mouth {
    /// What the studio calls it.
    name: &'static str,
    say: Say,
    secs: f32,
    /// `t`: seconds since it has said so; `k`: how much of it there is, 0 to 1.
    wear: fn(&mut Pose, f32, f32),
}
const MOUTHS: &[Mouth] = &[
    Mouth { name: "will not", say: Say::Mouth, secs: 1.1, wear: |p, _, k| mien::HUFFY.on(p, k) },
    // It bargains, with its head on one side and its tail wagging: this is going to be a good deal.
    Mouth { name: "bargains", say: Say::Bargain, secs: 1.3, wear: |p, t, k| {
        mien::SMUG.looking(0.0, 0.1).on(p, k);
        p.head.z += 0.20 * k;
        p.tail.x += 0.6 * osc(t, 4.0) * k;
    } },
    // It was not the one who said yes. It glares at those who did.
    Mouth { name: "feet", say: Say::Feet, secs: 1.4, wear: |p, t, k| {
        mien::HUFFY.strong(0.9).looking(0.0, -1.0).on(p, k);
        p.head.x -= 0.38 * k;
        p.lean.x -= 0.10 * k;
        p.foot[0].pitch += 0.5 * osc(t - 0.35, 3.0).abs() * hold(t - 0.35, 0.7, 0.05, 0.1);
    } },
];

/// All the ways it has to let them wait for this act, by name: behind those of `WAYS` come its own.
pub fn ways(act: &str) -> impl Iterator<Item = &'static str> {
    WAYS.iter().map(|w| w.name).chain(own(act).iter().map(|b| b.0))
}
/// The ways that only this act has, if it is a deed.
fn own(act: &str) -> &'static [(&'static str, fn() -> Box<dyn Act>)] {
    super::find(act).map_or(&[], |k| DEEDS[k].balks)
}
/// These have a stage, and need the sky over its head for what they show there, and on its right a chick holds up a sign that says what
/// to do: whatever it says just before hangs on its left.
fn staged(act: &str) -> bool {
    matches!(act, "rope" | "catch")
}

/// What it does about it that people want something of it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Back {
    /// It does it.
    Yes,
    /// It says that it will not, and is on its way already.
    Words,
    /// It lets them wait first, in this way (see `ways`).
    Wait(usize),
    /// It has a paper that says that it need not, with a stamp on it: it shows them that. (Which of `Memory::leave`.)
    Paper(usize),
}

/// It is less than so many seconds ago. (A clock that was wrong when that was written down does not count.)
fn since(now: f64, then: f64, secs: f64) -> bool {
    (0.0..secs).contains(&(now - then))
}

/// It has the day off, and need not do this: which paper says so (`Memory::leave`).
fn leave(p: &Pet, what: &str) -> Option<usize> {
    let k = work::LEAVES.iter().position(|w| *w == what)?;
    since(p.now.unix, p.memory.leave[k], LEAVE * DAY).then_some(k)
}

/// Does it talk back this time, when they want this act? Once in three times, never twice in a row; half of that is only words.
fn due(p: &mut Pet, what: &str) -> Back {
    let (now, level, k) = (p.now.unix, p.mood.level, usize::from(p.settings.sass > 1));
    let paper = leave(p, what);
    let s = &mut p.memory.sulks;
    s.asked = s.asked.saturating_add(1);
    let third = s.asked == PLAIN + 1;
    // They have not waited for it, and ask once more, or for something else.
    if p.act.name() == NAME {
        s.told(now);
    }
    // After a no there is always a yes.
    if std::mem::take(&mut s.balked) {
        s.row = 1;
        return Back::Yes;
    }
    let busy = p.world.typing || p.world.hush || p.hidden;
    if p.settings.sass == 0 || busy || level < SAYS || s.asked <= PLAIN || since(now, s.told, TOLD * MINUTE) {
        return Back::Yes;
    }
    if !third && s.row < IN_A_ROW[k] && p.rng.unit() >= LIKELY[k] {
        s.row += 1;
        return Back::Yes;
    }
    (s.balked, s.row) = (true, 0);
    let waits = third || paper.is_some() || p.bags.draw("balk, wait", 4, &mut p.rng) < OF_FOUR[k];
    let day = today(p.now);
    if s.day != day {
        (s.day, s.times) = (day, 0);
    }
    let meek = s.meek > now;
    let again = s.asked > TRIES && since(now, s.last, PAUSE[k] * MINUTE);
    if !waits || level < DAWDLES || meek || again || s.times >= A_DAY[k] {
        return Back::Words;
    }
    (s.last, s.times, s.waits) = (now, s.times + 1, s.waits.saturating_add(1));
    if let Some(k) = paper {
        return Back::Paper(k);
    }
    // The first of the ways that only this thing has comes first of all, and then they take turns: among all of them two that it has
    // for everything. (Those come out of one bag for all things: people have seen them elsewhere.)
    let own = own(what);
    let k = own.first().map_or(0, |(name, _)| p.bags.open(name, 0, own.len() + 2, &mut p.rng));
    Back::Wait(if k < own.len() { WAYS.len() + k } else { p.bags.draw("balks", WAYS.len(), &mut p.rng) })
}

impl Sulks {
    /// They have clicked, or asked once more, instead of waiting for it.
    fn told(&mut self, now: f64) {
        self.told = now;
        if std::mem::replace(&mut self.cut, true) {
            (self.meek, self.cut) = (now + MEEK * DAY, false);
        }
    }
    /// What was kept may have been written while the clock was wrong (`Pet::settle`).
    pub(crate) fn settle(&mut self, now: f64) {
        for t in [&mut self.last, &mut self.told] {
            *t = t.min(now).max(0.0);
        }
        self.meek = self.meek.min(now + MEEK * DAY).max(0.0);
    }
}

/// People want this of it, and that is what it does about it: `act`, sooner or later.
pub fn asked(p: &mut Pet, act: Box<dyn Act>) -> Box<dyn Act> {
    match due(p, act.name()) {
        Back::Yes => act,
        Back::Words => {
            let k = p.bags.draw("mouths", MOUTHS.len(), &mut p.rng);
            says(p, k, act.name());
            act
        }
        Back::Wait(way) => {
            p.pout = Some(Pout::new(None, act.name()));
            Box::new(Balk { quick: quick(p.memory.sulks.waits), ..Balk::new(way, act) })
        }
        Back::Paper(k) => {
            // (It is good for once.)
            p.memory.leave[k] = 0.0;
            p.ask(Ask::Save);
            p.pout = Some(Pout::new(None, act.name()));
            Box::new(Balk { quick: quick(p.memory.sulks.waits), ..Balk::showing(k, act) })
        }
    }
}

/// So many times as fast as the first time it is over when they have waited for it so often.
pub(super) fn quick(waits: u32) -> f32 {
    1.0 + (QUICK - 1.0) * smooth(KNOWN[0] as f32, KNOWN[1] as f32, waits as f32)
}

/// It has talked back, and this is what is still to be seen and to be read of that while it is doing the thing itself.
pub(crate) struct Pout {
    /// In which of its ways it only says so (`MOUTHS`). None: it lets them wait, and that is an act of its own.
    how: Option<usize>,
    /// What they want of it, and whether it does that by now; and what it has said about it.
    what: &'static str,
    begun: bool,
    words: String,
    /// And before that.
    first: String,
    t: f32,
    /// Since when it does something else.
    gone: f32,
}
/// So long its face needs to forget about it then.
const GONE: f32 = 0.18;

impl Pout {
    pub(super) fn new(how: Option<usize>, what: &'static str) -> Self {
        Pout { how, what, begun: false, words: String::new(), first: String::new(), t: 0.0, gone: 0.0 }
    }
}

/// It says that it will not, in one of these ways (`MOUTHS`), and goes on with what it does: `what`. For some things it has a no of
/// their own, "gym.no".
fn says(p: &mut Pet, how: usize, what: &'static str) {
    let words = match super::find(what).and_then(|k| super::lines(k, "no")).filter(|_| how == 0) {
        Some((bag, all)) => all[p.bags.draw(bag, all.len(), &mut p.rng)],
        None => lines::pick(MOUTHS[how].say, &mut p.bags, &mut p.rng).0,
    };
    p.pout = Some(Pout { words: words.to_string(), ..Pout::new(Some(how), what) });
    p.answers(words);
    if staged(what) {
        p.bubble.aside(true);
    }
}
/// The same for the studio and for tests, by name. False: there is no such way.
pub fn says_no(p: &mut Pet, how: &str) -> bool {
    let what = p.act.name();
    MOUTHS.iter().position(|m| m.name == how).map(|k| says(p, k, what)).is_some()
}
/// While it only says so, and does it already, its face says it as well. When people want something else by then, neither its face nor
/// its words go on about this.
pub(crate) fn pouts(p: &mut Pet, pose: &mut Pose, dt: f32) {
    let Some(mut q) = p.pout.take() else { return };
    let now = p.act.name();
    if now == NAME {
        // (The last of it may have to wait until the first has been read, and comes when it is already doing what they want.)
        let new = p.bubble.to_say().or(p.bubble.words()).filter(|w| *w != q.words).map(str::to_string);
        if let Some(w) = new {
            q.first = std::mem::replace(&mut q.words, w);
        }
    }
    let mine = |w: Option<&str>| w.is_some_and(|w| w == q.words || w == q.first);
    let hangs = mine(p.bubble.words()) || mine(p.bubble.to_say());
    q.begun |= now == q.what;
    // (It may have to put its sign away first.)
    if now != q.what && now != NAME && (q.begun || now != "sign") {
        if hangs && q.gone == 0.0 {
            p.bubble.cut();
            p.bubble.hush();
        }
        q.gone += dt;
    }
    q.t += dt;
    let mut on = now == NAME || !q.begun || hangs;
    if let Some(m) = q.how.map(|k| &MOUTHS[k]).filter(|m| q.t < m.secs) {
        (m.wear)(pose, q.t, hold(q.t, m.secs, 0.12, 0.35) * (1.0 - part(0.0, GONE, q.gone)));
        on = true;
    }
    p.pout = Some(q).filter(|q| on && q.gone < GONE);
}

impl Pet {
    /// They have thought better of it while it lets them wait (the key that ends a game, on a page): then it does not do it, and that is
    /// all. Nobody has been impatient with it. False: it lets nobody wait.
    pub fn never_mind(&mut self) -> bool {
        let waits = self.act.name() == NAME;
        if waits {
            self.play(Box::new(Idle::default()), 0.35);
        }
        waits
    }
}

pub struct Balk {
    way: usize,
    /// It does it in the way that only this thing has, with the things that belong to it.
    own: Option<Box<dyn Act>>,
    t: f32,
    dt: f32,
    /// It turns to this side.
    side: f32,
    /// How fast its clock goes (see `quick`).
    quick: f32,
    /// What it said when it gave in was about its feet: those are on their way already.
    feet: bool,
    /// They have opened its menu meanwhile: so long ago, and so long ago they have shut it again. And how much air is in its cheeks.
    open: f32,
    shut: f32,
    full: f32,
    then: Option<Box<dyn Act>>,
}

impl Balk {
    /// `way`: see `ways`.
    fn new(way: usize, then: Box<dyn Act>) -> Self {
        let own = way.checked_sub(WAYS.len()).and_then(|k| own(then.name()).get(k)).map(|b| b.1());
        Balk { way: way.min(WAYS.len() - 1), own, t: 0.0, dt: 0.0, side: 0.0, quick: 1.0, feet: false, open: 0.0, shut: 0.0, full: 0.0, then: Some(then) }
    }
    /// It shows them this paper of its.
    fn showing(k: usize, then: Box<dyn Act>) -> Self {
        Balk { own: Some(work::excuse(k)), ..Balk::new(0, then) }
    }
    /// For the studio and for tests: this way (`ways`), and then that.
    pub fn named(way: &str, then: Box<dyn Act>) -> Option<Self> {
        if way == PAPER {
            return Some(Balk::showing(work::LEAVES.iter().position(|w| *w == then.name())?, then));
        }
        let k = ways(then.name()).position(|w| w == way)?;
        Some(Balk::new(k, then))
    }
    /// That moment has just come.
    fn at(&self, x: f32) -> bool {
        self.t >= x && self.t - self.dt < x
    }
    /// It says this about what it is going to do in a moment.
    fn tell(&mut self, c: &mut Ctx, what: Say) {
        let words = lines::pick(what, c.bags, c.rng).0;
        c.say(words);
        self.feet = words.contains('脚');
        if self.then.as_ref().is_some_and(|a| staged(a.name())) {
            c.bubble.aside(true);
        }
        c.bubble.to_read();
    }
    /// It lets them wait in one of the ways it has for everything. False: that is over.
    fn plays(&mut self, c: &mut Ctx) -> bool {
        let way = &WAYS[self.way];
        (way.play)(self, c);
        if self.at(way.gives) {
            self.tell(c, way.says);
        }
        if self.feet {
            patters(c.pose, (self.t - way.gives) / self.quick);
        }
        self.t < way.secs
    }
    /// It is in a huff, and goes as soon as it has counted to two: that stands in its menu, and that is open. So it holds its breath and
    /// looks askance at it, for as long as it takes: no game begins behind a menu. When that is shut it has counted to the end. False:
    /// off it goes.
    fn counts(&mut self, c: &mut Ctx) -> bool {
        let (t, out, you) = (self.open, self.shut, hand(c, 1.0));
        let said = self.own.is_none() && self.t >= WAYS[self.way].gives;
        if out >= COUNTS && out - c.dt < COUNTS && !said {
            // (It says that only to those who have read it there.)
            let two = lines::feels(c.mood.band(), false, Some(Lately::Balking), c.now).contains("数到二");
            self.tell(c, if two { Say::Two } else { Say::Yields });
            c.sound(Sound::Ga, 1.06, 0.6);
            c.soft.kick(Node::Belly, Vec3::new(0.0, 1.0, 0.0));
        }
        let holds = out < COUNTS;
        glide(&mut self.full, if holds { 1.0 } else { 0.0 }, if holds { 0.10 } else { 0.04 }, c.dt);
        // (With its own things in its wings it stays as it is, but for its face.)
        let k = if self.own.is_some() { 0.0 } else { smooth(0.0, 0.30, t) };
        let mut p = gloom::over(c.pose, &Pose { curious: 0.0, ..Pose::default() }, k);
        // Now and then it has to swallow, and once more it holds the rest of it.
        let full = self.full * (1.0 - 0.45 * hold(t % 3.4 - 2.7, 0.5, 0.12, 0.25));
        // On a telephone the menu comes up from below, and there is no pointer in it.
        let look = if c.means == Means::Touch { [0.25 * you, -1.0] } else { [0.95 * you, -0.15] };
        mien::HUFFY.looking(look[0], look[1]).on(&mut p, smooth(0.0, 0.25, t) * smooth(0.0, 0.6, self.full));
        p.cheek = p.cheek.map(|c| c.max(1.35 * full));
        p.breath = p.breath.max(full);
        p.squash += 0.06 * full;
        p.head += Vec3::new(0.10, -0.30 * you, 0.05 * you) * full;
        wings(&mut p, 0.35 * full, -0.20 * full);
        gives_in(&mut p, out - COUNTS);
        if self.feet {
            patters(&mut p, out - COUNTS);
        }
        *c.pose = p;
        t < FORGOTTEN && out < if said { COUNTS } else { COUNTED }
    }
}

/// It says this first of all. (That it is quicker over for those who have often waited for it is no reason to say it to nobody: people read as
/// fast as ever.)
fn first(c: &mut Ctx, what: Say) {
    c.tell(what);
    c.bubble.to_read();
}

/// It turns its back on them, with its beak in the air, and its tail gives it away. Then one eye comes round: are they still there?
/// They are. Well then.
fn peeks(b: &Balk, c: &mut Ctx) {
    let (t, s) = (b.t, b.side);
    let p = &mut *c.pose;
    let away = hold(t - 0.05, 1.75, 0.28, 0.35);
    let peeps = hold(t - 1.05, 0.85, 0.16, 0.20);
    p.yaw += s * (2.45 * back_out(part(0.0, 0.34, t)).min(1.0) * away - 0.35 * peeps);
    p.head += Vec3::new(0.24 * away - 0.10 * peeps, -0.85 * s * peeps, 0.05 * s * peeps);
    p.tail.x += 1.7 * osc(t - 0.28, 4.0) * hold(t - 0.28, 0.98, 0.12, 0.18);
    mien::KEEN.looking(-s, 0.0).on(p, peeps);
    let well = hold(t - 1.95, 0.55, 0.15, 0.10);
    p.squash += 0.05 * well * (1.0 - smooth(2.15, 2.4, t));
    p.wing.iter_mut().for_each(|w| w.raise += 0.45 * hold(t - 1.95, 0.35, 0.12, 0.25));
    if b.at(0.10) {
        first(c, Say::Balk);
        c.sound(Sound::Ga, 0.92, 0.6);
    }
    if b.at(1.95) {
        c.soft.kick(Node::Belly, Vec3::new(0.0, 1.2, 0.0));
    }
}

/// It has heard that somebody wants something: that is seen before anything else.
fn hears(p: &mut Pose, t: f32) {
    let k = hold(t, 0.34, 0.06, 0.20);
    p.squash += 0.05 * k;
    p.tuft.y -= 0.30 * k;
}
/// It gives in: down for a moment, and up again.
fn gives_in(p: &mut Pose, t: f32) {
    p.squash += 0.06 * hold(t - 0.12, 0.40, 0.10, 0.20) - 0.07 * hold(t, 0.16, 0.06, 0.10);
}
/// Its feet are on their way already, one after the other, as fast as they can, and the rest of it stands there and knows nothing
/// about that.
fn patters(p: &mut Pose, t: f32) {
    let k = smooth(0.0, 0.12, t);
    for (f, s) in p.foot.iter_mut().zip([1.0, -1.0]) {
        let up = (s * osc(t, 3.2)).max(0.0) * k;
        f.at.y += 0.12 * up;
        f.pitch -= 0.40 * up;
    }
}
/// On which side of it their hand is.
fn hand(c: &Ctx, or: f32) -> f32 {
    c.hand.pointer.map_or(or, |p| if p.x < c.spot.x { -1.0 } else { 1.0 })
}

/// Has somebody said something? It looks up at the sky and hums a little song. But its tuft comes round to where they are, and
/// listens; and after a while one eye comes down as well, and stays there. Caught! Back up to the sky with it, and one more note.
fn deaf(b: &Balk, c: &mut Ctx) {
    let (t, s) = (b.t, b.side);
    let you = hand(c, -s);
    let p = &mut *c.pose;
    hears(p, t);
    let sky = hold(t - 0.18, 1.76, 0.24, 0.16);
    let sways = osc(t - 0.2, 0.9) * sky;
    mien::CURIOUS.looking(0.55 * s, 1.0).on(p, sky);
    p.head += Vec3::new(0.34 * sky, 0.42 * s * sky, 0.10 * sways);
    p.hips.x += 0.05 * sways;
    p.roll += 0.05 * sways;
    // Its wings are behind its back.
    wings(p, 0.22 * sky, -0.75 * sky);
    let listens = hold(t - 0.40, 1.55, 0.20, 0.20);
    p.tuft += Vec2::new(0.95 * you + 0.18 * osc(t, 5.0) * hold(t - 0.62, 0.34, 0.08, 0.12), 0.15) * listens;
    let glance = hold(t - 0.96, 0.66, 0.10, 0.05);
    mien::KEEN.looking(0.8 * you, -0.15).on(p, glance);
    p.head += Vec3::new(-0.10, -0.24 * s, 0.0) * glance;
    // That was too fast to be true.
    let caught = hold(t - 1.60, 0.30, 0.05, 0.22);
    p.squash += 0.05 * caught;
    p.head.x += 0.10 * caught;
    gives_in(p, t - 1.95);
    for (at, pitch) in [(0.34, 1.20), (0.62, 1.50), (0.86, 1.35), (1.68, 1.62)] {
        if b.at(at) {
            c.sound(Sound::Hum, pitch, 0.35);
        }
    }
    if b.at(0.22) {
        first(c, Say::Deaf);
    }
    if b.at(1.95) {
        c.sound(Sound::Ga, 1.08, 0.5);
    }
}

/// It blows itself up with all the no there is in it. One can hold that only for so long: out it goes. As flat as a pancake it lies there
/// and blinks, once. And then there is no reason left not to do it.
const BLOWN: f32 = 1.30;
fn deflates(b: &Balk, c: &mut Ctx) {
    let (t, s) = (b.t, b.side);
    let you = hand(c, -s);
    let p = &mut *c.pose;
    hears(p, t);
    let full = smooth(0.12, 0.86, t) * (1.0 - smooth(BLOWN, BLOWN + 0.14, t));
    mien::HUFFY.looking(-0.5 * you, 0.2).on(p, hold(t - 0.12, BLOWN - 0.08, 0.18, 0.12));
    // One eye asks how long this has to go on.
    let asks = hold(t - 0.88, 0.36, 0.08, 0.08);
    p.face.look = [p.face.look[0] + (0.9 * you - p.face.look[0]) * asks, p.face.look[1] * (1.0 - asks)];
    p.cheek = p.cheek.map(|k| k.max(1.5 * full));
    p.breath = p.breath.max(full);
    p.squash += 0.07 * full;
    p.hips.x += 0.010 * osc(t, 11.0) * hold(t - 0.72, BLOWN - 0.72, 0.25, 0.02);
    wings(p, 0.45 * full, -0.25 * full);
    // Off it goes, like a balloon that somebody has let go of.
    let after = t - BLOWN;
    let flies = if after > 0.0 { (-9.0 * after).exp() } else { 0.0 };
    p.roll += 0.14 * s * osc(after, 6.0) * flies;
    p.beak = p.beak.max(0.45 * hold(after, 0.22, 0.03, 0.12));
    let flat = hold(after - 0.03, 0.62, 0.10, 0.16);
    p.squash -= 0.30 * flat;
    p.head.x += 0.12 * flat;
    p.tuft.x += 0.55 * flat;
    // (Nothing else moves, and that one blink is its own.)
    p.life *= 1.0 - flat;
    let shuts = hold(after - 0.27, 0.17, 0.05, 0.07);
    p.face.eye.iter_mut().for_each(|e| (e.upper, e.lower) = (e.upper * (1.0 - 1.05 * shuts), e.lower * (1.0 - 0.85 * shuts)));
    if b.at(BLOWN) {
        c.sound(Sound::Puff, 0.95, 0.9);
        for x in [-0.30, 0.02, 0.32] {
            c.fx.pop(Bit::Puff, Vec2::new(x, 1.22), c.rng);
        }
        c.soft.kick(Node::Belly, Vec3::new(0.0, -1.4, 0.0));
    }
}

/// It does not stand on its feet: it sits, or is in the middle of a step.
fn sits(p: &Pose) -> bool {
    p.foot.iter().any(|f| f.at.length() > 0.10 || f.pitch.abs() > 0.30) || p.squash < 0.85 || p.at.y.abs() > 0.10
}

impl Act for Balk {
    fn name(&self) -> &'static str {
        NAME
    }
    fn busy(&self) -> bool {
        true
    }
    /// Fingers sink into it as ever, and then it goes at once.
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
            // What it was just saying has nothing to do with this.
            c.bubble.cut();
            c.bubble.hush();
            if sits(&c.plain) {
                self.t = -RISES * self.quick;
            }
        }
        if c.menu {
            (self.open, self.shut) = (self.open + c.dt, 0.0);
        } else if self.open > 0.0 {
            self.shut += c.dt;
        }
        // (As soon as they have opened its menu its own clock stands still.)
        let clock = (c.t, c.dt);
        self.dt = if self.open > 0.0 { 0.0 } else { c.dt * self.quick };
        self.t += self.dt;
        (c.t, c.dt) = (self.t, self.dt.max(1e-4));
        c.pose.curious = 0.0;
        let mut goes = if let Some(own) = &mut self.own { matches!(own.step(c), Flow::Stay) && self.t < LONGEST + ONCE * self.quick } else { self.plays(c) };
        (c.t, c.dt) = clock;
        if self.open > 0.0 {
            goes = self.counts(c);
        }
        // Somebody has touched it, or its things: they do not want to wait for it any longer. (But whoever knocks at what it hides in plays
        // along, and is answered at once.)
        let pressed = c.touches.iter().any(|t| matches!(t, Touch::Down(_)));
        if pressed && self.pads() {
            c.memory.sulks.cut = false;
        } else if pressed || c.poke.is_some() {
            c.memory.sulks.told(c.now.unix);
            // (Nor for its words.)
            c.bubble.cut();
        } else if goes {
            return Flow::Stay;
        } else if self.open >= FORGOTTEN {
            return Flow::Done;
        } else {
            // The best of it is what it said last. It does it all the same, and at once; but whatever it has to say about that waits until people
            // have read the other.
            c.memory.sulks.cut = false;
            c.bubble.to_read();
        }
        self.then.take().map_or(Flow::Done, Flow::Then)
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.own.as_mut().is_some_and(|a| a.pack(dt))
    }
    fn room(&self) -> Room {
        self.own.as_ref().map_or_else(Room::default, |a| a.room())
    }
    fn pace(&self) -> f32 {
        self.own.as_ref().map_or(crate::pace::USUAL, |a| a.pace())
    }
    fn reach(&self) -> [Reach; 2] {
        self.own.as_ref().map(|a| a.reach()).unwrap_or_default()
    }
    fn crown(&self, p: &Pose) -> f32 {
        self.own.as_ref().map_or(2.05 + p.at.y, |a| a.crown(p))
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.own.as_ref().is_some_and(|a| a.wants(at, on))
    }
    fn pads(&self) -> bool {
        self.own.as_ref().is_some_and(|a| a.pads())
    }
    fn wordless(&self) -> Option<f32> {
        self.own.as_ref().and_then(|a| a.wordless())
    }
    fn hides(&self, at: Vec2, of: Option<Region>) -> bool {
        self.own.as_ref().is_some_and(|a| a.hides(at, of))
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.own.iter().for_each(|a| a.props(rig, cam));
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        self.own.iter().for_each(|a| a.behind(c, cam));
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.own.iter().for_each(|a| a.front(c, cam));
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        self.own.iter().for_each(|a| a.ground(c, body, cam));
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.own.iter().for_each(|a| a.air(c, cam));
    }
}

#[cfg(test)]
mod tests {
    use super::super::scene::Scene;
    use super::*;
    use crate::acts::rope::Rope;

    #[test]
    fn it_is_soon_over_and_sooner_for_those_who_know_it() {
        assert!(WAYS.iter().all(|w| w.secs <= LONGEST));
        assert!(quick(1) == 1.0 && quick(12) > 1.2 && WAYS.iter().all(|w| w.secs / quick(99) < 1.7));
        // All of it is there each time: what it says, what is heard.
        for (k, w) in WAYS.iter().enumerate() {
            let over = |quick: f32| {
                let mut s = Scene::new(Box::new(Idle::new(9e9)));
                s.go(0.5);
                s.p.play(Box::new(Balk { quick, ..Balk::new(k, Box::new(Idle::new(9e9))) }), 0.35);
                let (mut secs, mut said, mut heard, mut after) = (0.0, Vec::new(), 0, 0);
                // (People do not read faster than ever: the last of it may still have to come when it is over.)
                while after < 120 {
                    s.go(1.0 / 60.0);
                    if s.p.doing() == NAME {
                        secs += 1.0 / 60.0;
                        heard += s.p.cues().len();
                    } else {
                        after += 1;
                    }
                    let words = s.p.words().map(str::to_string);
                    if words.is_some() && said.last() != words.as_ref() {
                        said.extend(words);
                    }
                }
                (secs, said.len(), heard)
            };
            let (slow, fast) = (over(1.0), over(QUICK));
            assert!((slow.0 - w.secs).abs() < 0.05 && (fast.0 - w.secs / QUICK).abs() < 0.05, "{}: {slow:?}, {fast:?}", w.name);
            assert!(slow.1 == fast.1 && slow.2 == fast.2, "{}: {slow:?}, {fast:?}", w.name);
        }
    }

    /// People ask for this and that all day long, every few minutes: what does it say?
    fn day(level: f32, sass: u8, every: f64, n: usize) -> Vec<Back> {
        let mut s = Scene::new(Box::new(Idle::new(9e9)));
        s.p.settings.sass = sass;
        (0..n).map(|_| {
            s.p.now = s.p.now.later(every);
            s.p.mood.level = level;
            due(&mut s.p, "rope")
        }).collect()
    }

    #[test]
    fn once_in_three_times_and_half_of_that_is_only_words() {
        let words = |all: &[Back]| all.iter().filter(|b| **b == Back::Words).count();
        let waits = |all: &[Back]| all.iter().filter(|b| matches!(b, Back::Wait(_))).count();
        let all = day(70.0, 1, 100.0 * MINUTE, 3000);
        assert_eq!(all[..2], [Back::Yes; 2]);
        assert!(matches!(all[2], Back::Wait(_)));
        assert!(all.windows(2).all(|w| w[0] == Back::Yes || w[1] == Back::Yes), "twice in a row");
        let no = words(&all) + waits(&all);
        assert!((930..=1070).contains(&no), "{no} of 3000");
        assert!((0.45..=0.55).contains(&(waits(&all) as f32 / no as f32)), "{} of them let people wait", waits(&all));
        // Every other minute, one afternoon and the next morning: hardly ever they have to wait, but it is as cheeky as before.
        let all = day(70.0, 1, 2.0 * MINUTE, 700);
        assert!((205..=265).contains(&(words(&all) + waits(&all))) && waits(&all) <= 2 * A_DAY[0] as usize, "{} and {}", words(&all), waits(&all));
        // Low, it is only words; sad, or if people do not like that, nothing of it.
        let low = day(35.0, 1, 25.0 * MINUTE, 300);
        assert!(waits(&low) == 0 && words(&low) > 80);
        for (level, sass) in [(12.0, 1), (70.0, 0)] {
            assert!(day(level, sass, 25.0 * MINUTE, 300).iter().all(|b| *b == Back::Yes));
        }
        // People who try one thing after the other see it more than once, and then there are pauses.
        for sass in [1, 2] {
            let first: Vec<_> = (0..20).map(|_| waits(&day(70.0, sass, MINUTE, TRIES as usize))).collect();
            assert!(first.iter().all(|n| (1..=4).contains(n)) && first.iter().sum::<usize>() >= 36, "{first:?}");
        }
        // Whoever likes it stubborn hears a no nearly every other time, and has to wait more often as well; but never twice in a row.
        let more = day(70.0, 2, 100.0 * MINUTE, 3000);
        let n = words(&more) + waits(&more);
        assert!((1250..=1430).contains(&n) && waits(&more) as f32 > 1.6 * waits(&day(70.0, 1, 100.0 * MINUTE, 3000)) as f32, "{n}, {}", waits(&more));
        assert!(more.windows(2).all(|w| w[0] == Back::Yes || w[1] == Back::Yes), "twice in a row");
    }

    /// Whoever asks again and again does not find out when the next no comes, nor which one that will be; and it is never good for long.
    #[test]
    fn nobody_can_count_along() {
        for sass in [1, 2] {
            let all = day(70.0, sass, 100.0 * MINUTE, 3000);
            let rows: Vec<usize> = all[3..].split(|b| *b != Back::Yes).map(<[_]>::len).collect();
            // (The last one is cut off.)
            let rows = &rows[..rows.len() - 1];
            let most = IN_A_ROW[sass as usize - 1] as usize;
            assert!(rows.iter().all(|n| (1..=most).contains(n)), "{rows:?}");
            for n in 1..=most {
                let share = rows.iter().filter(|r| **r == n).count() as f32 / rows.len() as f32;
                assert!((0.03..0.85).contains(&share), "stubborn {sass}: {n} in a row are {share} of all");
            }
            // One after the other: words or waits, and how it goes on after each of them.
            let kinds: Vec<bool> = all[3..].iter().filter(|b| **b != Back::Yes).map(|b| *b == Back::Words).collect();
            let same = kinds.windows(2).filter(|w| w[0] == w[1]).count() as f32 / kinds.len() as f32;
            assert!((0.2..0.8).contains(&same), "stubborn {sass}: {same} of them are like the one before");
        }
    }

    /// It stands about, and people see it. Then it lets them wait before it skips.
    fn waiting(way: &str, then: &'static str) -> Scene {
        waiting_at(0.0, way, then)
    }
    /// The same so many seconds later on that day: its menu has another line for every quarter of an hour.
    fn waiting_at(secs: f64, way: &str, then: &'static str) -> Scene {
        let mut s = Scene::later(Box::new(Idle::new(9e9)), secs);
        s.go(0.5);
        s.p.pout = Some(Pout::new(None, then));
        s.p.play(super::super::balks(&format!("{way},{then}")).unwrap(), 0.35);
        s
    }

    /// Somebody opens its menu meanwhile, and in there stands that it counts to two: it does not begin behind that, however long they read.
    /// It says two as soon as that is shut, and goes.
    #[test]
    fn it_holds_its_breath_as_long_as_its_menu_is_open() {
        let two = lines::lines(Say::Two).iter().map(|l| l.0);
        let (two, mut counted): (Vec<_>, _) = (two.collect(), 0);
        for (i, (way, after)) in WAYS.iter().flat_map(|w| [0.1, 0.7, 1.4, 2.1].map(|t| (w, t))).enumerate() {
            let mut s = waiting_at(i as f64 * 900.0, way.name, if i % 2 == 0 { "rope" } else { "catch" });
            s.go(after);
            assert!(s.p.face().is_some(), "the menu does not know where its face is");
            let read = s.p.menu();
            let says_so = format!("{read:?}").contains("数到二");
            for _ in 0..50 {
                s.go(0.1);
                assert_eq!(s.p.doing(), NAME, "{} after {after} s: it begins behind the menu", way.name);
            }
            // It looks at us, or at the menu, with its cheeks full.
            assert!(s.p.pose().yaw.abs() < 0.1 && s.p.pose().cheek[0] > 0.6, "{:?}", s.p.pose());
            let told = s.p.words().map(str::to_string);
            s.p.menu_closed();
            s.go(0.3);
            let says = s.p.words().map(str::to_string);
            if after < way.gives as f64 {
                assert!(says.is_some() && says != told, "{} after {after} s: it says nothing", way.name);
                assert_eq!(two.contains(&says.as_deref().unwrap()), says_so, "{says:?}");
                counted += says_so as i32;
            }
            s.go(0.7);
            assert!(matches!(s.p.doing(), "rope" | "catch"), "{} after {after} s: it does {}", way.name, s.p.doing());
        }
        assert!(counted > 0, "it never counts");
        // What they choose in there comes at once, and nobody counts.
        let mut s = waiting("peeks", "rope");
        s.go(0.5);
        s.p.menu();
        s.go(1.0);
        s.p.command(crate::menu::id::EAT);
        s.p.menu_closed();
        s.go(0.4);
        assert!(s.p.doing() == "feed" && !s.p.words().is_some_and(|w| two.contains(&w)), "{}, {:?}", s.p.doing(), s.p.words());
        // Whoever has forgotten the menu has forgotten the game.
        let mut s = waiting("peeks", "rope");
        s.go(0.5);
        s.p.menu();
        s.go(FORGOTTEN as f64 + 5.0);
        assert!(s.p.doing() != NAME && s.p.doing() != "rope", "{}", s.p.doing());
    }

    /// The key that ends a game on a page: it does not do it then, and that is not the same as not to wait for it.
    #[test]
    fn they_may_think_better_of_it() {
        for after in [0.1, 1.0, 2.2] {
            let mut s = waiting("peeks", "rope");
            s.go(after);
            let told = s.p.memory.sulks;
            assert!(s.p.never_mind() && s.p.doing() == "idle");
            s.go(4.0);
            assert!(s.p.doing() != "rope" && s.p.words().is_none(), "{}, {:?}", s.p.doing(), s.p.words());
            assert_eq!((s.p.memory.sulks.told, s.p.memory.sulks.cut), (told.told, told.cut));
        }
        assert!(!Scene::new(Box::new(Idle::new(9e9))).p.never_mind());
    }

    /// It has said that it will not, and does it already; then they want something else. Nothing of that hangs on: neither its huff nor
    /// what it has said about it.
    #[test]
    fn another_wish_ends_its_huff() {
        use crate::menu::id;
        let cross = |p: &Pet| p.pose().face.worry < -0.35 && p.pose().face.brow > 0.4;
        for (what, after) in [id::BED, id::HIDE, id::EAT, id::SIGN, id::QUIET].into_iter().flat_map(|w| [0.3, 0.9, 1.7].map(|t| (w, t))) {
            let mut s = Scene::new(Box::new(Idle::new(9e9)));
            s.go(0.5);
            s.p.play(Box::new(Rope::new(true)), 0.35);
            assert!(says_no(&mut s.p, "will not"));
            s.go(after);
            let words = s.p.words().map(str::to_string);
            assert!(words.is_some() && (after > 0.9 || cross(&s.p)), "after {after} s: {words:?}, {:?}", s.p.pose().face);
            s.p.command(what);
            s.go(0.35);
            assert!(s.p.doing() != "rope" && s.p.words() != words.as_deref(), "{what} after {after} s: it still says {words:?}");
            assert!(!cross(&s.p), "{what} after {after} s: it is still in a huff");
        }
        // The same when it lets them wait.
        for what in [id::BED, id::HIDE, id::EAT] {
            let mut s = waiting("peeks", "rope");
            s.go(0.6);
            let words = s.p.words().map(str::to_string);
            s.p.command(what);
            s.go(0.35);
            assert!(words.is_some() && s.p.words() != words.as_deref(), "{what}: it still says {words:?}");
        }
        // But into the game it goes with it.
        let mut s = waiting("peeks", "rope");
        s.go(3.2);
        assert!(s.p.doing() == "rope" && s.p.words().is_some());
    }

    /// Off its egg it first gets onto its feet, and then it turns round. That is over in time as well.
    #[test]
    fn it_gets_onto_its_feet_first() {
        for way in WAYS {
            let mut s = Scene::new(Box::new(Idle::new(9e9)));
            s.p.command(crate::menu::id::QUIET);
            s.go(8.0);
            assert_eq!(s.p.doing(), "brood");
            s.p.play(super::super::balks(&format!("{},rope", way.name)).unwrap(), 0.35);
            let mut secs = 0.0;
            while s.p.doing() == NAME {
                s.go(1.0 / 60.0);
                secs += 1.0 / 60.0;
                // (On its egg it has turned round twice.)
                let (p, tau) = (s.p.pose(), std::f32::consts::TAU);
                let yaw = (p.yaw + 0.5 * tau).rem_euclid(tau) - 0.5 * tau;
                assert!(yaw.abs() < 0.35 || !sits(p), "{} after {secs:.2} s: it turns by {yaw:.2} with its feet at {:?}", way.name, p.foot);
            }
            assert!(secs <= LONGEST + 0.05, "{}: {secs} s", way.name);
        }
        // Whoever stands there anyway does not wait for that.
        let mut s = waiting("peeks", "rope");
        s.go(0.35);
        assert!(s.p.pose().yaw.abs() > 1.2, "{}", s.p.pose().yaw);
    }

    /// What it says is true: when its feet are on their way they are, also after somebody has looked into its menu meanwhile.
    #[test]
    fn its_feet_do_what_it_says_of_them() {
        let (mut on, mut off) = ([0; 2], [0; 2]);
        for i in 0..48 {
            let (mut s, menu) = (waiting(["peeks", "deaf"][i % 2], "rope"), i / 2 % 2);
            (0..i).for_each(|_| _ = s.p.rng.unit());
            if menu > 0 {
                s.go(0.7);
                s.p.menu();
                s.go(0.8);
                s.p.menu_closed();
            }
            let mut high = [0.0f32; 2];
            while s.p.doing() == NAME {
                s.go(1.0 / 60.0);
                for (h, f) in high.iter_mut().zip(s.p.pose().foot) {
                    *h = h.max(f.at.y);
                }
            }
            let feet = s.p.words().is_some_and(|w| w.contains('脚'));
            (on[menu], off[menu]) = (on[menu] + feet as i32, off[menu] + !feet as i32);
            assert!(if feet { high.iter().all(|h| *h > 0.08) } else { high.iter().all(|h| *h < 0.03) }, "{:?}: {high:?}", s.p.words());
        }
        assert!(on.iter().chain(&off).all(|n| *n > 0), "{on:?}, {off:?}");
    }

    /// Air out: flat it lies there, and long enough for a joke, with one blink; and then it says something. Whatever it was saying before
    /// that is gone from the first moment on.
    #[test]
    fn it_lies_there_like_a_pancake() {
        let mut s = Scene::new(Box::new(Idle::new(9e9)));
        s.go(0.5);
        s.p.bubble.insist("稳稳的，没漏气。");
        s.go(0.4);
        s.p.play(super::super::balks("deflates,rope").unwrap(), 0.35);
        s.go(0.3);
        assert!(s.p.words().is_none(), "{:?}", s.p.words());
        let (mut flat, mut blinks, mut shut, mut said) = (0.0, 0, false, None);
        while s.p.doing() == NAME {
            s.go(1.0 / 60.0);
            let p = s.p.pose();
            if p.squash < 0.78 {
                flat += 1.0 / 60.0;
                let now = p.face.eye[0].upper < 0.3;
                blinks += (now && !shut) as i32;
                shut = now;
            }
            if said.is_none() && s.p.words().is_some() {
                said = Some(flat);
            }
        }
        assert!((0.4..0.65).contains(&flat) && blinks == 1, "flat for {flat} s, {blinks} blinks");
        assert!(said.is_some_and(|t| t > 0.25), "it speaks after {said:?} s");
    }

    /// The things that lie there while it lets them wait are a part of it: whoever presses one of them does not want to wait either.
    #[test]
    fn a_press_on_its_things_is_one_on_itself() {
        struct Thing;
        impl Act for Thing {
            fn name(&self) -> &'static str {
                "thing"
            }
            fn step(&mut self, _: &mut Ctx) -> Flow {
                Flow::Stay
            }
            fn wants(&self, at: Vec2, _: Option<Region>) -> bool {
                at.distance(Vec2::new(1.5, 0.3)) < 0.3
            }
        }
        for (x, goes) in [(1.5, true), (2.5, false)] {
            let mut s = Scene::new(Box::new(Idle::new(9e9)));
            s.go(0.5);
            s.p.play(Box::new(Balk { own: Some(Box::new(Thing)), ..Balk::new(0, Box::new(Rope::new(true))) }), 0.35);
            s.go(0.8);
            s.p.pointer(crate::pet::Pointer::Down(s.p.spot + Vec2::new(x, -0.3) * s.p.unit()));
            s.go(0.1);
            assert_eq!((s.p.doing(), s.p.memory.sulks.told > 0.0), if goes { ("rope", true) } else { (NAME, false) });
        }
    }

    /// Its ear is round before its eye, and that stays long enough to be caught.
    #[test]
    fn it_is_caught_listening() {
        let mut s = waiting("deaf", "rope");
        let (mut ear, mut eye, mut t) = (None, 0.0, 0.0);
        s.p.pointer(crate::pet::Pointer::Move(s.p.spot + Vec2::new(400.0, -100.0)));
        while s.p.doing() == NAME && s.p.act_t < 1.9 {
            s.go(1.0 / 60.0);
            t += 1.0 / 60.0;
            let p = s.p.pose();
            if ear.is_none() && p.tuft.x > 0.5 {
                ear = Some(t);
            }
            if p.face.look[0] > 0.5 && p.face.look[1] < 0.2 {
                assert!(ear.is_some_and(|e| t > e + 0.25), "its eye comes after {t} s, its ear after {ear:?}");
                eye += 1.0 / 60.0;
            }
        }
        assert!(eye > 0.42, "one glance of {eye} s");
    }

    /// Its back says no, and its tail says yes all the while.
    #[test]
    fn its_tail_gives_it_away() {
        let mut s = waiting("peeks", "rope");
        let (mut turns, mut side, mut far) = (0, 0.0, 0.0f32);
        while s.p.doing() == NAME {
            s.go(1.0 / 60.0);
            let p = s.p.pose();
            if p.yaw.abs() > 1.9 {
                far = far.max(p.tail.x.abs());
                if p.tail.x.abs() > 0.8 && p.tail.x.signum() != side {
                    (side, turns) = (p.tail.x.signum(), turns + 1);
                }
            }
        }
        assert!(turns >= 5 && far > 1.3, "{turns} times, as far as {far}");
    }

    /// What only this deed has is seen first, and then it is never far away; and what it has for everything is seen as well.
    #[test]
    fn its_own_ways_come_first_and_then_all_of_them_take_turns() {
        for d in DEEDS.iter().filter(|d| !d.balks.is_empty()) {
            let mut s = Scene::new(Box::new(Idle::new(9e9)));
            let mut seen = Vec::new();
            for _ in 0..4000 {
                s.p.now = s.p.now.later(100.0 * MINUTE);
                s.p.mood.level = 70.0;
                if let Back::Wait(w) = due(&mut s.p, d.name) {
                    seen.push(w);
                }
            }
            let own = WAYS.len()..WAYS.len() + d.balks.len();
            assert_eq!(seen[0], own.start, "{}: {seen:?}", d.name);
            assert_eq!(ways(d.name).count(), own.end);
            assert!((0..own.end).all(|w| seen.contains(&w)), "{} never does some of them", d.name);
            let share = seen.iter().filter(|w| own.contains(w)).count() as f32 / seen.len() as f32;
            assert!((share - own.len() as f32 / (own.len() + 2) as f32).abs() < 0.06, "{}: {share} of them are its own", d.name);
        }
    }
}
