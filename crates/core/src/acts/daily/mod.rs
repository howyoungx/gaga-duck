//! Little contrary scenes of its days. Nobody asks for them: people run into them when they rub it, pinch it, feed it, go away and come
//! back. Its beak says no, its body has long gone there, and its eyes come back to see whether anybody has noticed.
//!
//!   `stuck`   they have rubbed its head and open their hand: the head stays at it          (`let_go`, from touch.rs)
//!   `backs`   they have pinched it again and again, and stop: it backs up to their hand    (brain.rs, `next`)
//!   `so`      it is not hungry, and looks away; but its beak opens                         (brain.rs, `grant`; feed/mod.rs)
//!   `melts`   they are away: it goes flat, and has never lain there when they come near    (brain.rs, `next`)
//!   `waits`   they are away for long: it sits there and looks the way they went            (brain.rs, `urge`)
//!   `stare`   their pointer rests on its face: it takes that for a staring match           (stare.rs, `urge`)
//!   `bite`    their pointer dawdles before its beak: it bites, and hangs on it                  (bite.rs, `urge`)
//!   `chime`   the clock strikes, and so does it: once too often                       (chime.rs, `urge`)
//!   `dizzy`   their pointer goes round and round it: it goes along until it is dizzy       (dizzy.rs, `urge`)
//!   `caught`  they have pressed it as it lay there flat, waited, or backed up, and let go: how that ends  (`let_go`, from touch.rs)
//!
//! What it does when it is poked in the middle of something is together/huff.rs. When a scene may come, and how often: see `Account` and
//! `may`. None of them is `firm`, and people never wait for one: a finger, the menu, its bed cut in at any moment.
use super::together::huff;
use super::{Act, Ctx};
use crate::hand::Hold;
use crate::lines::{lines, Say};
use crate::mien;
use crate::mood::{today, Band};
use crate::pet::{Means, Pet};
use crate::pose::Pose;
use crate::rig::Region;
use crate::util::{bump, hold, part, smooth};
use glam::{Vec2, Vec3};

mod backs;
mod bite;
pub mod chime;
mod dizzy;
mod melts;
pub mod so;
mod stare;
mod stuck;
mod waits;

use backs::Backs;
use melts::Melts;
use stuck::{Stuck, Way};
use waits::Waits;

/// As long as it does this, its head is held without a hand (touch.rs, `fingers`).
pub const STUCK: &str = stuck::NAME;
/// It may be hanging on their pointer: then it is not by itself, and its sounds are heard (pet.rs).
pub const BITE: &str = bite::NAME;
/// They have pressed it as it lay there flat, sat there and waited, or had its back turned to them; and let go. What that scene ends with
/// comes under this name.
const CAUGHT: &str = "caught";
/// They only pressed it: for so many seconds at most. (Whoever holds it for longer gets the answer to that.)
const PRESSED: f32 = 1.2;

/// They are only funny as long as they are rare: so many within an hour, all in all, and the same one not twice in a row (after so long
/// nobody would call it that). Those that people find when they come back, at most so often in one day.
const HOURLY: usize = 4;
const HOUR: f64 = 3600.0;
const AGAIN: f64 = 3.0 * HOUR;
const DAILY: u32 = 2;
/// Sadder than this it is in no mood for any of them.
const GLUM: f32 = 20.0;
/// One in so many heads that are rubbed sticks; and one in so many times it is not hungry it is cool about it.
const STICKS: usize = 4;
const COOL: usize = 3;
/// They are away for so many seconds: then it goes flat.
const ALONE: f32 = 300.0;

/// What it has shown people of these. It is not written down: whoever starts the program again may meet one sooner, and no harm done.
#[derive(Clone, Debug)]
pub struct Account {
    /// When the last ones were (unix seconds), the newest first; and which one that was.
    shown: [f64; HOURLY],
    last: &'static str,
    /// When it was pinched, the newest first; and where fingers have let go of it last (desktop pixels).
    pinched: [f64; backs::OFTEN],
    place: Vec2,
    /// How often they have found it flat, and waiting for them, on which day. And: it is, and nobody has seen it yet.
    day: u32,
    found: [u32; 2],
    unseen: bool,
    /// When it was last in the middle of one that can be `CAUGHT`, which one that was, and how it was turned.
    amid: Option<(f64, &'static str, f32)>,
    stares: stare::Tally,
    turns: dizzy::Tally,
    bites: bite::Tally,
    chimes: chime::Tally,
}
impl Default for Account {
    fn default() -> Self {
        Account { shown: [f64::MIN; HOURLY], last: "", pinched: [f64::MIN; backs::OFTEN], place: Vec2::ZERO, day: 0, found: [0; 2], unseen: false, amid: None, stares: Default::default(), bites: Default::default(), chimes: Default::default(), turns: Default::default() }
    }
}
impl Account {
    /// Fingers have let go of it, here.
    pub fn pinch(&mut self, now: f64, place: Vec2) {
        self.pinched.rotate_right(1);
        (self.pinched[0], self.place) = (now, place);
    }
    /// The clock on the wall was set: everything is as long ago as before.
    pub fn shift(&mut self, secs: f64) {
        self.shown.iter_mut().chain(&mut self.pinched).for_each(|t| *t += secs);
        self.chimes.forget();
    }
    fn enter(&mut self, name: &'static str, now: f64) {
        self.shown.rotate_right(1);
        (self.shown[0], self.last, self.unseen) = (now, name, false);
    }
    /// They are back, and there it lies, or sits: now it counts.
    fn seen(&mut self, name: &'static str, now: f64) {
        if self.unseen {
            self.enter(name, now);
            self.found[(name == waits::NAME) as usize] += 1;
        }
    }
}

/// Is it in the mood for any of them, whatever it has shown lately?
fn calm(p: &Pet) -> bool {
    let w = p.world;
    let calm = p.brooding().is_none() && !p.hidden && !w.typing && !w.hush && p.sign.is_none() && !p.bedtime() && p.skew == 0.0;
    calm && p.settings.sass > 0 && p.mood.level >= GLUM
}
/// What a hand begins, somebody who has only just met it may begin, too: they have a minute for it, and not ten. But it has to be out of
/// its egg for so many seconds, and its hello said.
fn met(p: &Pet, secs: f64) -> bool {
    !(0.0..secs).contains(&(p.now.unix - p.memory.born))
}
/// May this one come now? Not if people do not like it cheeky, not in quiet company, not while they work, not with its wings full, not
/// when it is tired or sad, and not while they turn its clock.
fn may(p: &Pet, name: &str) -> bool {
    let a = &p.brain.daily;
    let since = |k: usize| p.now.unix - a.shown[k];
    calm(p) && (a.last != name || since(0) >= AGAIN) && since(HOURLY - 1) >= HOUR
}
/// One of those that people find when they come back: may it begin? (It counts as soon as somebody sees it, and not before.)
fn finds(p: &mut Pet, name: &str) -> bool {
    let (day, i) = (today(p.now), (name == waits::NAME) as usize);
    if p.brain.daily.day != day {
        (p.brain.daily.day, p.brain.daily.found) = (day, [0; 2]);
    }
    p.brain.daily.unseen = p.brain.daily.found[i] < DAILY && may(p, name);
    p.brain.daily.unseen
}

/// Fingers have let go of it. If they came down in the middle of one of these, that ends as it ends; and if they have rubbed its head for a
/// good while, that may stay at them.
pub fn let_go(p: &mut Pet, h: &Hold) -> Option<Box<dyn Act>> {
    let now = p.now.unix;
    if let Some((_, name, yaw)) = p.brain.daily.amid.take().filter(|a| now - a.0 < h.time as f64 + 1.0) {
        p.brain.daily.seen(name, now);
        // (A pinched beak quacks, whatever comes of it. In the middle of a pancake it is easily hit.)
        let beak = h.region == Region::Beak;
        if (!beak || name == melts::NAME) && h.time < PRESSED && h.rubbed < 0.5 && p.settings.sass > 0 {
            let side = if h.to.x < p.spot.x { -1.0 } else { 1.0 };
            return Some(match name {
                melts::NAME => Box::new(Melts::caught(side, beak)),
                waits::NAME => Box::new(Waits::caught(yaw)),
                _ => Box::new(Backs::caught(-yaw.signum())),
            });
        }
    }
    let long = h.region == Region::Head && h.time >= stuck::RUBBED && h.rubbed > 0.7 * stuck::RUBBED;
    if !long || !may(p, stuck::NAME) || p.bags.draw("sticks", STICKS, &mut p.rng) > 0 {
        return None;
    }
    p.brain.daily.enter(stuck::NAME, now);
    let way = stuck::WAYS[p.bags.draw("stuck", stuck::WAYS.len(), &mut p.rng)];
    // (On glass there is no hand any more as soon as it lets go.)
    let way = if p.means == Means::Touch && way == Way::Pops { Way::Late } else { way };
    Some(Box::new(Stuck::new(way, h.at, h.out, p.plain.yaw)))
}

/// They give it something to eat. Is it cool about that?
pub fn cool(p: &mut Pet) -> bool {
    let sated = p.mood.fed(p.now) && !p.mood.full(p.now) && !p.mood.weak();
    let yes = sated && may(p, so::NAME) && p.bags.draw("so", COOL, &mut p.rng) == 0;
    if yes {
        p.brain.daily.enter(so::NAME, p.now.unix);
    }
    yes
}

/// What it was doing is over, and nobody wants anything. (Asked from `brain::next`.)
pub fn next(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (t, a) = (p.now.unix, &p.brain.daily);
    if p.doing() == "react" {
        let often = t - a.pinched[backs::OFTEN - 1] < backs::LATELY && t - a.pinched[0] < backs::JUST;
        // (On glass a hand leaves nothing but the memory of where it was.)
        let place = if p.means == Means::Touch { a.place } else { p.hand.pointer? };
        let hand = (place - p.spot) / p.unit();
        let side = if hand.x < 0.0 { -1.0 } else { 1.0 };
        let (area, x) = (p.area(), p.spot.x);
        let room = if side > 0.0 { x - area.x } else { area.x + area.w - x } / p.unit();
        let there = hand.x.abs() < backs::NEAR[0] && (-backs::NEAR[1]..0.3).contains(&hand.y);
        if !often || !there || room < backs::GOES + 1.0 || !p.settings.roam || !may(p, backs::NAME) {
            return None;
        }
        p.brain.daily.enter(backs::NAME, t);
        return Some(Box::new(Backs::new(side, Some(place))));
    }
    let away = p.world.quiet > ALONE && p.world.quiet < melts::ENOUGH;
    if p.doing() != "idle" || !away || p.mood.band() < Band::Calm || !finds(p, melts::NAME) {
        return None;
    }
    Some(Box::new(Melts::new(false, false)))
}

/// They come back, and find it like that: this is their greeting, and no other one follows.
pub fn greets(p: &Pet) -> bool {
    matches!(p.doing(), melts::NAME | waits::NAME | CAUGHT)
}

/// In every tick in which nothing else is due (from `brain::urge`): they are away for long, and it sits down to wait for them.
pub fn urge(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (name, now, shows) = (p.doing(), p.now.unix, p.plain);
    // (Going round it comes first: a hand that does that does not dawdle.)
    if let Some(a) = dizzy::urge(p).or_else(|| bite::urge(p)).or_else(|| chime::urge(p)).or_else(|| stare::urge(p)) {
        return Some(a);
    }
    // In case that fingers come down on it now.
    let amid = match name {
        melts::NAME => shows.squash < melts::SEEN,
        waits::NAME => shows.yaw.abs() > 0.5,
        backs::NAME => Backs::turned(shows.yaw),
        _ => false,
    };
    let was = std::mem::replace(&mut p.brain.daily.amid, amid.then_some((now, name, shows.yaw)));
    if greets(p) {
        // (Few pictures a second, and it is up again before the next one: they have seen it all the same.)
        if p.world.quiet < 1.0 && !p.world.typing && (amid || was.is_some_and(|w| w.1 == name)) {
            p.brain.daily.seen(name, now);
        } else if p.brain.daily.last == name {
            // It counts from the moment at which it is over.
            p.brain.daily.shown[0] = now;
        }
        return None;
    }
    let sits = p.world.quiet > waits::LONG && matches!(name, "idle" | "nap");
    if !sits || !finds(p, waits::NAME) {
        return None;
    }
    // The way they went: there the pointer still lies. (Off the page there is none: then it looks to where there is more room.)
    let (area, x) = (p.area(), p.spot.x);
    let to = p.hand.pointer.map_or(area.x + 0.5 * area.w, |q| q.x);
    Some(Box::new(Waits::new(if to < x { -1.0 } else { 1.0 }, false)))
}

/// Where the pointer is, from the spot it stands on (duck units, y up).
fn pointer(c: &Ctx) -> Option<Vec2> {
    c.hand.pointer.map(|p| Vec2::new(p.x - c.spot.x, c.spot.y - p.y) / c.unit)
}

/// Its tail wags, -1 to 1: seen from the side that is up and down, and from the front the rest of it has to help.
fn wags(p: &mut Pose, w: f32) {
    p.tail = Vec2::new(0.8 * w, 0.42 + 0.42 * w);
    p.lean.y += 0.07 * w;
    p.hips.x += 0.018 * w;
}

/// So far it turns its side to people: from there on its whole tail is seen.
const ASIDE: f32 = 1.38;

/// Says one of its lines for this; the very first time the first of them, which tells best what this is about.
fn tells(c: &mut Ctx, say: Say) {
    let (all, name) = (lines(say), match say { Say::Stuck => "Stuck", Say::Backs => "Backs", Say::Melts => "Melts", _ => "Waits" });
    let i = c.bags.open(name, 0, all.len(), c.rng);
    c.say(all[i].0);
}

/// The end that all of them have in common.
struct Beat {
    /// Seconds since it began, and how long it is.
    t: f32,
    len: f32,
    /// Where people are: 1 the right of the picture, -1 the left.
    side: f32,
    says: Option<Say>,
}

/// It was nothing: it turns its side to them, cheeks full of air, and says so. But like that its tail is seen, and that has its own
/// opinion (which is up to the scene). Then its eyes come back, without its head, to see whether anybody has noticed. Laid over the
/// pose; before its time it does nothing.
fn looks_away(c: &mut Ctx, b: Beat) {
    let Beat { t, len, side: s, says } = b;
    if t < 0.0 {
        return;
    }
    if let Some(say) = says.filter(|_| t - c.dt < 0.0 && c.settings.talk) {
        tells(c, say);
    }
    let on = hold(t, len, 0.16, 0.24);
    // The eyes come back in one jump, and it feels found out: that is the joke.
    let back = smooth(1.00, 1.05, t) * on;
    let p = &mut *c.pose;
    mien::HUFFY.looking(-s * 0.9, 0.35).on(p, on);
    let caught = mien::HUFFY.mix(&mien::SHY.looking(0.0, 0.0), 0.62).looking(s, 0.12);
    caught.on(p, back);
    p.yaw -= s * ASIDE * on;
    p.head += Vec3::new(0.10 * on - 0.06 * back, s * (0.62 * on + 0.12 * back), s * 0.05 * on);
    // (The wing on that side does not hang before it.)
    p.wing[(s < 0.0) as usize].swing += 0.35 * on;
    p.squash -= 0.015 * on;
    // Turned round in a hop: no foot slides.
    p.at.y += 0.07 * (bump(part(0.0, 0.18, t)) + bump(part(len - 0.24, len, t)));
    p.curious = 0.0;
}

/// Starts one by its name: for the studio, for tests. After a comma: how it ends (stuck: "pops", "falls", "late"; melts: "flat", it
/// lies there already; waits: "sits", it does already; so: which food; and "caught" for backs, melts and waits: they have just let go of
/// it), "stare", and "left" for the other side. And "huff": it waits to be poked (together/huff.rs, `Shown::new` for what comes after the comma).
#[optimize(size)]
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    if let Some(how) = with.strip_prefix("huff") {
        return huff::Shown::new(how).map(|s| Box::new(s) as Box<dyn Act>);
    }
    if let Some(how) = with.strip_prefix("chime,") {
        return chime::by_name(how);
    }
    let mut w = with.split(',');
    let name = w.next()?;
    let (mut side, mut how) = (1.0, "");
    for q in w {
        if q == "left" { side = -1.0 } else { how = q }
    }
    Some(match name {
        stuck::NAME => {
            let way = match how {
                "" | "pops" => Way::Pops,
                "falls" => Way::Falls,
                "late" => Way::Late,
                _ => return None,
            };
            Box::new(Stuck::seen(way, side))
        }
        backs::NAME if how == CAUGHT => Box::new(Backs::caught(side)),
        melts::NAME if how == CAUGHT => Box::new(Melts::caught(side, false)),
        waits::NAME if how == CAUGHT => Box::new(Waits::caught(side)),
        backs::NAME => Box::new(Backs::new(side, None)),
        melts::NAME => Box::new(Melts::new(how == "flat", true)),
        waits::NAME => Box::new(Waits::new(side, how == "sits")),
        stare::NAME => Box::new(stare::Stare::new(None)),
        // ("misses": its teeth close on nothing.)
        bite::NAME => Box::new(bite::Bite::new(how == "misses")),
        // How many times round; "back": and then the other way. ("dizzy,8", "dizzy,back")
        dizzy::NAME => Box::new(dizzy::Dizzy::seen(how.parse().unwrap_or(3.0), how == "back", side)),
        // The meal after which it says so: the food by its number.
        so::NAME => Box::new(super::feed::Feed::new(how.parse().unwrap_or(1)).cool(true)),
        _ => return None,
    })
}
