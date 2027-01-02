//! Decides what it does next. Acts end by themselves (`next`) or are cut short when something more important
//! comes up (`urge`): something people asked for, bedtime, no heart left. The rules are in docs/design.md.
use crate::acts::{aide, away, big, brood::Brood, catch::Catch, daily, descend, edge, feed::Feed, gesture, gloom::{self, Gloom, Sat, Sit}, idle::Idle, keepy, meet, rope::Rope, sign, sleep::Sleep, together, trip, walk, year, Act, Touch};
use crate::lines::{festival, lines, Say};
use crate::memory::Memory;
use crate::mood::{today, Band, Care};
use crate::pet::{Ask, Pet, Settings, World};
use crate::props::{food, souvenir};
use crate::touch::{Pointer, Press};
use crate::util::Now;
use glam::Vec2;

/// Something people asked for, from the menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish {
    Eat(u8),
    Rope,
    Catch,
    /// Do something together: which of together::DEEDS.
    Do(u8),
    /// Something out of its drawer: the line of the menu (`grow::grant`).
    Grow(u32),
    /// Something of the town: the line of the menu (`town::grant`).
    Town(u32),
    Bed,
    Up,
    /// Sit with it for a while. And then somebody has picked it up in the middle of that: sit on.
    Sit,
    SitOn(Sat),
    /// Do not go (it is just leaving).
    Stay,
    /// Quiet company: for half an hour, for an hour, until it goes to bed (0, 1, 2). Enough of it.
    Quiet(u8),
    Enough,
    /// From now on it may start with the computer (what they answer when it asks).
    Autostart,
    /// While it is away: call it; send it a letter (its place in pond::LETTERS); put food out; light a lamp.
    Call,
    Write(u8),
    Snack,
    Lamp,
    /// Hold up a sign (which of sign::TEXTS); put it away; have its picture copied.
    Sign(u8),
    SignDown,
    Copy,
    Hide,
    Show,
    Quit,
}

impl Wish {
    /// Any food.
    pub const ANY: u8 = u8::MAX;
    /// In bed it has to get up for this first.
    pub(crate) fn rouses(self) -> bool {
        matches!(self, Wish::Eat(_) | Wish::Rope | Wish::Catch | Wish::Do(_) | Wish::Grow(_) | Wish::Town(_) | Wish::Sit | Wish::Quiet(_) | Wish::Sign(_))
    }
}

const MINUTE: f64 = 60.0;
const HOUR: f64 = 60.0 * MINUTE;
/// So many minutes after its hour it gets up even if nobody is there.
const SLEEPS_IN: u32 = 240;
/// Woken at night it stays up for so many minutes, and for as many again after every kindness.
const WOKEN: f64 = 20.0;
/// At its hour it yawns so often, goes to bed when nobody has touched anything for so many seconds, and waits for that
/// no longer than so many minutes.
const YAWNS: u8 = 3;
const REST: f32 = 20.0;
const PATIENCE: f64 = 30.0;
/// So many minutes after it hatched it is in a hurry to show people what there is to see.
const YOUNG: f64 = 10.0;
/// So many seconds between one hint and the next, or whatever it said before.
const HINT: f64 = 60.0;
/// A present of its own every so many days at most, and only in the first minutes of the day together (hours).
const FINDS: u32 = 4;
const MEETING: f32 = 0.1;
/// Somebody who moved the mouse so many seconds ago is there to see it.
const THERE: f32 = 60.0;
/// Whoever has its menu open for longer than so many seconds has forgotten it.
const READS: f64 = 120.0;
/// Until so many minutes past midnight it can still say that a new year has come.
const LATE: u32 = 15;
/// People have turned its clock: for so many seconds it begins nothing by itself.
const PAUSE: f64 = 90.0;

/// What the brain keeps in mind while the program runs. Times are unix seconds: from then on it may happen again.
#[derive(Clone, Debug, Default)]
pub struct Brain {
    pub(crate) wish: Option<Wish>,
    /// They have been granted that, but first it has to free its wings (acts/sign.rs): a finger may cut in before it begins. Or
    /// before it has come to its end (`Act::owes`).
    pub(crate) owes: Option<Wish>,
    /// Somebody has come with a card (acts/visit/).
    pub(crate) visited: f64,
    big: f64,
    stroll: f64,
    talk: f64,
    hint: f64,
    /// Woken in the night: until when it stays up. Told to sleep by day: until when it naps.
    up_until: f64,
    nap_until: f64,
    /// Its hour has come: since when it has been getting ready for bed, how often it has yawned, and when it did last.
    tired: Option<f64>,
    yawns: u8,
    yawned: f64,
    /// People have sent it to bed, or it was there already and something has cut in: it goes at once.
    pub(crate) to_bed: bool,
    /// How much kindness there had been when it last looked (Mood::cares).
    cares: u32,
    /// When somebody last put it down, and where (nothing: it has not looked yet); and whether that is yet to be saved.
    put_down: f64,
    home: Option<Vec2>,
    moved: bool,
    /// Since when people have been at the computer without a break, and when it last spoke of it.
    at_work: f64,
    spoke_of_rest: f64,
    /// So long nobody was there until just now (seconds), and when that was. It has not greeted them yet.
    absent: f32,
    back: f64,
    /// When it last spoke, whatever made it; and when people last typed something.
    spoke: f64,
    typed: f64,
    /// What it is about to do was asked for by people.
    pub(crate) asked: bool,
    /// Since when something fills the whole screen (a film, a talk).
    full: Option<f64>,
    /// People have just turned its clock on or back.
    pub(crate) jumped: Option<f64>,
    /// They have let hours go by at once without a kind word for it, and have not seen yet what that did to it.
    pub(crate) wilts: bool,
    /// Until then it takes out the right sign at once.
    pub(crate) no_slip: f64,
    /// They have just said that it may start with the computer.
    promised: bool,
    /// The last new year it has spoken of (Now::date); and the one that came while they had their hands full. The last evening on which
    /// it has told them that it stays up.
    pub(crate) new_year: u32,
    missed: u32,
    watch: u32,
    /// On the last day of a year: they have had it put up its board for the new one, and have not told it otherwise since. It takes that
    /// up again whenever its wings are free.
    board: bool,
    /// On the last day of a year: from then on it may have a look under the last page again.
    pub(crate) peek: f64,
    /// When its menu was opened, until it is closed again.
    pub(crate) menu: f64,
    /// The last little things it did: they have to wait.
    pub(crate) recent: [&'static str; 6],
    /// The last bigger thing it took up by itself: the next one is another.
    pub(crate) film: &'static str,
    /// How often it has worked beside people, and on which day.
    beside: (u32, u32),
    /// What it has shown them of its little contrary scenes (acts/daily).
    pub(crate) daily: daily::Account,
}

impl Brain {
    /// Nobody has been there for so many seconds, until `now`.
    pub(crate) fn away(&mut self, secs: f32, now: f64) {
        (self.absent, self.back) = (self.absent.max(secs), now);
    }
    /// People have turned its clock so many seconds on, to `now`. What it means to do or say of its own accord is as far away
    /// as before, and a little further if it was about to begin: first they are to see what the hours have done. And what they
    /// had asked for belongs to another hour.
    pub(crate) fn skip(&mut self, secs: f64, now: f64) {
        (self.wish, self.owes) = (None, None);
        for t in [&mut self.big, &mut self.stroll, &mut self.talk, &mut self.hint, &mut self.peek] {
            *t = (*t + secs).max(now + PAUSE);
        }
    }
    /// The clock on the wall was set: everything is as far away as before.
    pub(crate) fn shift(&mut self, secs: f64) {
        for t in [&mut self.big, &mut self.stroll, &mut self.talk, &mut self.hint, &mut self.up_until, &mut self.nap_until, &mut self.put_down, &mut self.at_work, &mut self.spoke_of_rest, &mut self.spoke, &mut self.typed, &mut self.back, &mut self.yawned, &mut self.no_slip, &mut self.menu, &mut self.peek] {
            *t += secs;
        }
        if let Some(t) = &mut self.tired {
            *t += secs;
        }
        if let Some(t) = &mut self.full {
            *t += secs;
        }
        self.daily.shift(secs);
    }
}

/// Is it night by its own clock?
pub fn night(s: &Settings, now: &Now) -> bool {
    let (t, bed, wake) = (now.minutes(), s.bed, s.wake);
    if bed <= wake { t >= bed && t < wake } else { t >= bed || t < wake }
}

impl Pet {
    /// Should it be in bed now?
    pub fn bedtime(&self) -> bool {
        let t = self.now.unix;
        // Just out of the egg, late in the evening: people have only begun to know it.
        let new = (0.0..30.0 * MINUTE).contains(&(t - self.memory.born));
        t < self.brain.nap_until || !new && t >= self.brain.up_until && !self.sees_it_in() && (night(&self.settings, &self.now) || self.sleeps_in())
    }
    /// With its board for the new year it does not go to bed on the last evening of the old one: it stays up until that is over, and a
    /// little longer, whatever its wings are needed for meanwhile.
    fn sees_it_in(&self) -> bool {
        self.brain.board && last_day(self.now)
    }
    /// How loud a shell plays its sounds. At night others are in bed, even if it is up; and so it is when it takes a nap: then
    /// 8 dB less, about half as loud to the ear.
    pub fn volume(&self) -> f32 {
        self.settings.volume * if self.bedtime() || night(&self.settings, &self.now) { 0.4 } else { 1.0 }
    }
    /// Past the hour at which it gets up, but nobody is there to be told good morning: it sleeps on, not all day.
    fn sleeps_in(&self) -> bool {
        let late = (self.now.minutes() + 1440 - self.settings.wake) % 1440;
        self.asleep() && late < SLEEPS_IN && (self.world.quiet > 60.0 || self.world.hush || self.world.typing)
    }
    pub fn asleep(&self) -> bool {
        self.act.asleep()
    }
    /// Somebody has it in his hand, or it has just been let go of.
    pub(crate) fn held(&self) -> bool {
        self.press != Press::None || matches!(self.doing(), "carry" | "drop" | keepy::NAME | descend::NAME)
    }
    /// It stands there with a sign for people.
    pub(crate) fn holds(&self) -> bool {
        self.sign.as_ref().is_some_and(|s| s.stays())
    }
    /// Is that still to be done?
    fn owes(&self, w: Wish) -> bool {
        match w {
            Wish::SignDown => self.holds(),
            Wish::Sign(k) => !self.holds() || self.sign.as_ref().is_some_and(|s| s.text() != k as usize),
            _ => true,
        }
    }
    /// They have chosen something, and then touched it before that was over: here it comes.
    fn recall(&mut self) {
        let owes = self.brain.owes.take().filter(|w| self.owes(*w));
        self.brain.wish = self.brain.wish.or(owes);
    }
    /// Gone to the pond, for so many more seconds.
    pub fn gone(&self) -> Option<f64> {
        self.memory.trip.as_ref().map(|t| t.left(self.now.unix))
    }
    pub fn wish(&mut self, w: Wish) {
        self.brain.wish = Some(w);
        // (A sign that they have chosen stays when their time machine is back.)
        if let (Wish::Sign(_), Some(b)) = (w, &mut self.before) {
            b.shows = false;
        }
        // Whatever comes of it, called from the pond or out of its bed: it is for them.
        self.own = false;
        // It had lost all heart, and they want something with it: that counts from this moment on. Else it would lie down in the
        // rain again if anything came between, or be off with its bundle. (Quiet company does it good by itself, see `grant`.)
        if self.mood.level <= 0.0 && self.gone().is_none() {
            match w {
                Wish::Eat(_) | Wish::Snack => self.mood.hopes(self.now),
                Wish::Rope | Wish::Catch | Wish::Do(_) | Wish::Grow(_) | Wish::Town(_) | Wish::Sit | Wish::Sign(_) => heartens(self),
                _ => {}
            }
        }
    }
    /// Behind the edge of the screen, or in the air on its way out (acts/edge.rs).
    fn hides(&self) -> bool {
        self.doing() == "edge" && self.act.strays()
    }
    /// It is wanted on the screen: out it jumps. True: it is not there yet.
    fn comes_out(&mut self) -> bool {
        let hides = self.hides();
        if hides {
            self.touches.push(Touch::Out);
        }
        hides
    }
    /// Just out of the egg.
    pub(crate) fn young(&self) -> bool {
        (0.0..YOUNG * MINUTE).contains(&(self.now.unix - self.memory.born))
    }
    /// Up in the night, or no longer at its nap.
    pub(crate) fn stay_up(&mut self) {
        let b = &mut self.brain;
        (b.nap_until, b.to_bed, b.tired) = (0.0, false, None);
        // Not worth going to bed again for less than an hour.
        let left = (self.settings.wake + 1440 - self.now.minutes()) % 1440;
        let long = if left < 60 { left as f64 + 1.0 } else { 0.0 }.max(WOKEN);
        b.up_until = b.up_until.max(self.now.unix + long * MINUTE);
    }
    pub(crate) fn sent_to_bed(&mut self) {
        (self.brain.up_until, self.brain.to_bed, self.brain.board) = (0.0, true, false);
        // By day, or just out of its egg, it would not go by itself.
        if !self.bedtime() {
            self.brain.nap_until = self.now.unix + 45.0 * MINUTE;
        }
    }
    fn at(&self, minutes: (f64, f64), u: f32) -> f64 {
        self.now.unix + (minutes.0 + (minutes.1 - minutes.0) * u as f64) * MINUTE
    }
    /// Its own things begin all over again, one after the other: a bigger one, a walk, a word.
    fn afresh(&mut self, new: bool) {
        let u = [self.rng.unit(), self.rng.unit(), self.rng.unit()];
        self.brain.big = self.at(if new { (0.8, 1.2) } else { (4.0, 8.0) }, u[0]);
        self.brain.stroll = self.at(if new { (2.5, 3.5) } else { (12.0, 20.0) }, u[1]);
        self.brain.talk = self.at((8.0, 20.0), u[2]);
        self.brain.peek = self.at((1.0, 3.0), u[0]);
    }
    /// The egg it sits on opens now: quiet company is over. What it has kept back all the while does not come at once.
    fn hatches(&mut self) {
        self.memory.quiet = 0.0;
        self.ask(Ask::Save);
        self.afresh(false);
        self.brain.hint = self.brain.big;
    }
}

/// The very first act after the program has started.
pub fn first(p: &mut Pet) -> Box<dyn Act> {
    p.afresh(p.memory.born <= 0.0 || p.young());
    p.brain.at_work = p.now.unix;
    // Nobody has put it down just now: it has been standing here.
    p.brain.home = Some(p.home);
    if p.memory.born <= 0.0 {
        return Box::new(meet::Egg::new());
    }
    place(p).or_else(|| edge::back(p)).unwrap_or_else(|| Box::new(meet::Hello::new()))
}

/// Where it has to be at this hour, whatever it was doing: at the pond, at the door, in bed.
pub fn place(p: &Pet) -> Option<Box<dyn Act>> {
    match p.gone() {
        Some(left) if left > 0.0 => Some(Box::new(away::Away::new())),
        Some(_) => Some(Box::new(trip::Back::new())),
        None if p.bedtime() => Some(Box::new(Sleep::new("asleep"))),
        None if p.brooding().is_some() => Some(Box::new(Brood::again())),
        None => None,
    }
}

/// The least number of minutes between two things it says without having been asked: the sadder, the quieter.
/// (At zero it speaks in gloom.rs.)
fn silence(b: Band) -> f64 {
    match b {
        Band::Gloom | Band::Sad => 90.0,
        Band::Low => 60.0,
        _ => 30.0,
    }
}

/// It has said something not long ago: for now it says nothing more without having been asked.
pub(crate) fn hushed(p: &Pet) -> bool {
    p.now.unix - p.brain.spoke < silence(p.mood.band()) * MINUTE
}

/// What comes after an act has ended by itself.
pub fn next(p: &mut Pet) -> Box<dyn Act> {
    p.recall();
    // As long as it holds up a sign it stands there with it.
    if p.holds() {
        return Box::new(sign::Hold::new());
    }
    // Whatever has come between: back onto its egg.
    if p.brooding().is_some() && !p.bedtime() {
        return Box::new(Brood::again());
    }
    // Its menu is open: what comes next is up to people, and it reads along meanwhile (reads.rs).
    if p.brain.menu > 0.0 && p.now.unix - p.brain.menu < READS {
        return Box::new(Idle::new(3.0));
    }
    // Ready for bed it begins nothing any more: it stands about, and yawns now and then.
    if p.brain.tired.is_some() {
        let long = p.rng.range(110.0, 200.0);
        return if p.doing() == "idle" { gesture::by_name("yawn") } else { None }.unwrap_or_else(|| Box::new(Idle::new(long)));
    }
    let young = p.young();
    if let Some(a) = if young { None } else { daily::next(p) } {
        return a;
    }
    // Sad, it does not get up between one while at its puddle and the next.
    let mopes = p.doing() == "low" && gloom::mopes(&p.mood);
    let board = p.sees_it_in();
    if p.doing() != "idle" && !mopes {
        return Box::new(Idle::new(match p.mood.band() {
            _ if board => p.rng.range(4.0, 8.0),
            _ if young => p.rng.range(8.0, 20.0),
            Band::Happy => p.rng.range(18.0, 50.0),
            Band::Calm => p.rng.range(25.0, 70.0),
            _ => p.rng.range(40.0, 90.0),
        }));
    }
    // Hidden, it is as good as in front of a full screen: nobody can see what it does, or read what it says.
    let (t, w) = (p.now.unix, World { hush: p.world.hush || p.hidden, ..p.world });
    // Whatever they wanted with it is over: back to where people have hidden it. (Not after they have woken it at night, and
    // not from under their hand.)
    if !w.typing && !w.hush && (!near(p) || w.quiet >= REST) && p.words().is_none() && t >= p.brain.up_until {
        if let Some(a) = edge::back(p) {
            return a;
        }
    }
    // Its board for the new year goes up again. (What it has just said is read first.)
    if board && !w.typing && !w.hush {
        return if p.words().is_none() { Box::new(sign::Play::again(true)) } else { Box::new(Idle::new(3.0)) };
    }
    // Hours without a kind word have brought it down so far that people can see it, if they are there.
    if !w.typing && !w.hush && w.quiet < 120.0 && p.mood.wilts() {
        return Box::new(gloom::Wilt::new());
    }
    if let Some(s) = once(p, w) {
        p.say(s);
        return Box::new(Idle::new(8.0));
    }
    let least = silence(p.mood.band());
    if p.settings.talk && t >= p.brain.talk && t - p.brain.spoke >= least * MINUTE && !w.typing && !w.hush && w.quiet < 120.0 && !daily::chime::nears(p, least) {
        let u = p.rng.unit();
        p.brain.talk = p.at((least, least + 25.0), u);
        if !crate::grow::temper::talks(p) {
            let s = topic(p);
            p.say(s);
        }
    }
    // How it feels can be seen, but it does not begin to move for that while people work.
    if mopes || !w.typing && !w.hush && w.quiet < 1800.0 {
        if let Some(a) = gloom::mope(p) {
            return a;
        }
    }
    if year::hangs(p) && t >= p.brain.peek && !w.typing && w.quiet < 1800.0 {
        let u = p.rng.unit();
        p.brain.peek = p.at((40.0, 80.0), u);
        return Box::new(year::Peek::default());
    }
    // The last minutes of a year it does not leave its calendar any more.
    let waits = year::soon(p.now);
    if t >= p.brain.big && !waits && !young {
        if let Some(a) = beside(p, w) {
            let u = p.rng.unit();
            p.brain.big = p.at((12.0, 20.0), u);
            return a;
        }
    }
    if t >= p.brain.big && !waits && !w.typing && w.quiet < 1800.0 {
        let u = p.rng.unit();
        p.brain.big = p.at((12.0, 20.0), u);
        if let Some(a) = big::pick(p) {
            return a;
        }
    }
    // It keeps still while people work, when the pointer is near, and where it has just been put. (Somebody who has just
    // met it will hardly take the hand off the mouse for long.)
    let (rests, stays) = if young { (4.0, 1.0) } else { (20.0, 10.0) };
    if p.settings.roam && !waits && t >= p.brain.stroll && w.quiet > rests && w.quiet < 1800.0 && !w.typing && !near(p) && !w.hush && t - p.brain.put_down > stays * MINUTE {
        let u = p.rng.unit();
        p.brain.stroll = p.at((15.0, 30.0), u);
        if let Some(a) = walk::stroll(p) {
            return a;
        }
    }
    // Somebody has kept it from coming home from its stroll, or a film needed more room than there is.
    if !w.typing && !w.hush && w.quiet > 5.0 && !near(p) {
        if let Some(a) = walk::home(p) {
            return a;
        }
    }
    // Whoever has just met it will not watch it squat for minutes.
    gesture::small(p).filter(|g| !young || g.name() != "squat").unwrap_or_else(|| Box::new(Idle::new(if young { 8.0 } else { 20.0 })))
}

/// People have been at work for so many minutes: from then on it takes out something to do, too, beside them, where it stands
/// (acts/together/beside.rs). That is the one thing it begins while they type: it makes no sound, and goes by the time of their last
/// press only. So often in one day.
const AT_WORK: f64 = 25.0;
const BESIDE: u32 = 4;
fn beside(p: &mut Pet, w: World) -> Option<Box<dyn Act>> {
    let day = today(p.now);
    if p.brain.beside.0 != day {
        p.brain.beside = (day, 0);
    }
    let works = p.now.unix - p.brain.at_work > AT_WORK * MINUTE && w.quiet < 10.0 && !w.hush;
    if !works || p.brain.beside.1 >= BESIDE || p.mood.band() < Band::Calm {
        return None;
    }
    let a = together::along(p)?;
    p.brain.beside.1 += 1;
    Some(a)
}

/// Is the pointer close beside it?
fn near(p: &Pet) -> bool {
    p.hand.pointer.is_some_and(|q| q.distance(p.spot) < 260.0 * p.area().scale)
}

/// Whoever has typed something in the last so many seconds may be writing to somebody; from this hour on it does not wait for that any more.
const WRITES: f64 = 60.0;
const LAST: u8 = 21;
/// From this hour on it is the last evening of a year.
const EVE: u8 = 17;
/// Which new year people wish each other just now (see `lines::new_year`), and how many days of it have gone by: 0 on its first day, -1 on
/// the day before.
fn new_year_of(now: Now) -> Option<(Say, i64)> {
    crate::lines::new_year(now).map(|(s, first)| (s, now.date() as i64 - first as i64))
}
/// The last day of a year, until the new one is a few minutes old. (Its days begin at five.)
fn last_day(now: Now) -> bool {
    new_year_of(now).is_some_and(|(_, day)| day == -1 && now.hour >= 5 || day == 0 && (now.minutes() as f64) < WOKEN)
}
/// What it says once in its life: three hints, to people who have not found out by themselves; and on the third day a
/// question. Once at every turn of the year, too: when people write to each other, on the evening before and on the first day, and for two
/// more days after the lunar new year.
fn once(p: &mut Pet, w: World) -> Option<Say> {
    let year = new_year_of(p.now);
    if year.is_none() {
        p.memory.knows &= !Memory::WISHED;
    }
    let (t, knows) = (p.now.unix, p.memory.knows);
    if t < p.brain.hint || t - p.brain.spoke < HINT || !p.settings.talk || w.typing || w.hush || w.quiet > THERE || p.mood.band() < Band::Low {
        return None;
    }
    // (By the evening nobody may have touched it all day. In low spirits it gives no hints; but of a new year there is only one.)
    let calm = p.mood.band() > Band::Low;
    let days = p.now.date() as i64 - p.now.later(p.memory.born - t).date() as i64;
    let asks = p.can_autostart && !p.settings.autostart && days >= 2 && w.quiet < 10.0;
    let turns = year.filter(|(s, day)| match *day {
        -1 => p.now.hour >= EVE,
        day => day == 0 || *s == Say::Spring && (1..=2).contains(&day),
    });
    let year = if turns.is_some_and(|y| y.0 == Say::Spring) { Say::AskSpring } else { Say::AskYear };
    // They write to somebody just then: it waits until a whole minute has gone by since the last key. If there is no such minute all
    // evening, a short pause is enough.
    let turns = turns.is_some() && (t - p.brain.typed >= WRITES || p.now.hour >= LAST);
    let all = [
        (Say::HintPinch, Memory::PINCHED, calm),
        (Say::HintLift, Memory::LIFTED, calm),
        (Say::HintMenu, Memory::MENU, calm),
        (year, Memory::WISHED, turns),
        (Say::AskAutostart, Memory::ASKED, asks && calm),
    ];
    let (s, bit, _) = all.into_iter().find(|(_, bit, now)| knows & bit == 0 && *now)?;
    p.memory.knows |= bit;
    p.ask(Ask::Save);
    Some(s)
}

/// In high spirits it has found something for people, when they meet for the first time that day.
fn finds(p: &mut Pet) {
    let met = p.mood.seen > 0.0 && p.mood.seen < MEETING && p.world.quiet < 5.0;
    if !met || p.mood.band() != Band::Happy || p.memory.gift.is_some() {
        return;
    }
    let (day, born) = (today(p.now), today(p.now.later(p.memory.born - p.now.unix)));
    // (If that was on a day that is still to come, the clock was wrong then.)
    if day == born || day.wrapping_sub(p.memory.found) < FINDS {
        return;
    }
    let had = &p.memory.souvenirs;
    let all = 0..souvenir::NAMES.len() as u8;
    let new: Vec<u8> = all.clone().filter(|k| !had.contains(k)).collect();
    let may = if new.is_empty() { all.filter(|k| had.last() != Some(k)).collect() } else { new };
    p.memory.gift = Some(*p.rng.pick(&may));
    p.memory.found = day;
    p.ask(Ask::Save);
}

/// Something to say without having been asked.
fn topic(p: &mut Pet) -> Say {
    let (h, d, t) = (p.now.hour, p.now.weekday, p.now.unix);
    match p.mood.band() {
        Band::Gloom => return Say::Gloom,
        Band::Sad => return Say::Sad,
        Band::Low => return Say::Lonely,
        _ => {}
    }
    // On a festival the first thing it says by itself is about that, unless it has greeted them with it. (Midnight comes
    // when it comes: see `new_year`.)
    if let Some(s) = festival(p.now).filter(|s| *s != Say::Midnight && p.memory.greeted != today(p.now)) {
        p.memory.greeted = today(p.now);
        return s;
    }
    if t < p.mood.moody && p.rng.chance(0.4) {
        return Say::Moody;
    }
    if t - p.brain.at_work > 90.0 * MINUTE && t - p.brain.spoke_of_rest > 120.0 * MINUTE {
        p.brain.spoke_of_rest = t;
        return Say::Rest;
    }
    let mut may = vec![Say::Chat, Say::Chat, Say::Chat, Say::Praise];
    // The mouse has not stirred for half a minute, close beside it.
    if p.world.quiet > 30.0 && near(p) {
        may.extend([Say::Pointer; 4]);
    }
    if !p.mood.played(p.now) && (9..21).contains(&h) {
        may.push(Say::Play);
    }
    if !p.mood.fed(p.now) && (7..21).contains(&h) {
        may.extend([Say::Hungry, Say::Hungry]);
    }
    match (d, h) {
        (1, 6..=11) => may.push(Say::Monday),
        (5, 15..=22) => may.push(Say::Friday),
        _ => {}
    }
    if !(5..23).contains(&h) {
        may.extend([Say::LateNight, Say::LateNight]);
    }
    if p.mood.band() == Band::Happy {
        may.push(Say::Happy);
    }
    *p.rng.pick(&may)
}

/// What `urge` has it do without a wish: is that its own idea? Not if they have sent it to bed, have turned its clock to see
/// just that, or have cheered it up.
pub fn own(p: &Pet, act: &str) -> bool {
    !p.brain.to_bed && p.skew == 0.0 && act != "madeup"
}

/// Asked in every tick: must something else begin right now, whatever it is doing?
pub fn urge(p: &mut Pet) -> Option<Box<dyn Act>> {
    let t = p.now.unix;
    if p.world.quiet > 300.0 {
        p.brain.at_work = t;
    }
    if p.brain.home != Some(p.home) {
        p.brain.moved = p.brain.home.replace(p.home).is_some();
        p.brain.put_down = t;
        if edge::left(p) {
            p.memory.edge = 0;
        }
    }
    // Whatever becomes of the computer, it stays where people have put it. (They may put it down more than once.)
    if p.brain.moved && t - p.brain.put_down > 1.0 {
        p.brain.moved = false;
        p.ask(Ask::Save);
    }
    // The computer has slept, and a night has gone by with it: that egg was yesterday's. It says good morning instead.
    if p.brooding() == Some(0.0) && today(p.now.later(p.memory.quiet - t)) != today(p.now) {
        p.memory.quiet = 0.0;
        p.ask(Ask::Save);
        if p.doing() == "brood" {
            return Some(Box::new(Idle::default()));
        }
    }
    // Somebody comes back to the computer. It greets them when it has a chance to, soon, or not at all. (Before that
    // they have to get past the lock: there nobody can see it, but they are here.)
    let quiet = p.world.quiet;
    if p.brooding().is_some() {
        p.brain.absent = 0.0;
    } else if quiet >= 5.0 {
        p.brain.away(quiet, t);
    } else if p.brain.absent <= 600.0 || t - p.brain.back > 600.0 || p.hidden || p.asleep() || p.gone().is_some() || p.doing() == "edge" || daily::greets(p) {
        // (Where people have hidden it, there it stays.)
        p.brain.absent = 0.0;
    }
    let full = if p.world.hush {
        p.brain.full.get_or_insert(t);
        None
    } else {
        p.brain.full.take()
    };
    if p.words().is_some() {
        p.brain.spoke = t;
    }
    if p.world.typing {
        p.brain.typed = t;
    }
    // (While they are out it holds up another one for them; and marks it gives itself. Sent to bed it still has it in its wings for a moment.)
    let kept = p.sign.as_ref().filter(|s| s.stays() && (sign::LEAVING..sign::CHOICES).contains(&s.text()));
    p.brain.board = last_day(p.now) && !p.brain.to_bed && kept.map_or(p.brain.board, |s| s.text() == sign::NEW_YEAR);
    // Somebody was kind to it meanwhile. Or it does not get up for that, in its bed.
    p.brain.wilts &= p.brain.cares == p.mood.cares && !p.asleep() && p.gone().is_none();
    // It notices when people turn its clock: often enough nothing else tells them that anything has happened. (Hours alone do.
    // They are no joke.) If there is a sign to be put away at that hour, or to be taken out again, it says so after that: whatever it says
    // before is over as soon as a sign moves. (Where the hours are to be seen in it, it says nothing, and does not make up for that later.)
    let moves = |p: &Pet, at: f64| {
        let begins = matches!(p.brain.wish, Some(Wish::Sign(_) | Wish::SignDown)) || p.holds() && t - at < 0.5;
        !p.brain.wilts && (begins || p.doing() == "sign" && p.act.busy())
    };
    let jumped = p.brain.jumped.is_some_and(|at| p.world.hush || !moves(p, at)) && p.brain.jumped.take().is_some();
    if jumped && !p.world.hush {
        if p.hidden {
            p.ask(Ask::Show);
        }
        if p.gone().is_none() && !p.brain.wilts {
            if p.mood.band() == Band::Gloom {
                p.say(Say::Gloom);
            } else if !trip::greets(p) {
                // (Its first words after a trip are about that: they see it come home.)
                p.say(Say::ClockJump);
            }
        }
    }
    // By now the program around us has done what they have said yes to; or it could not, and has put the setting right.
    if std::mem::take(&mut p.brain.promised) && p.settings.autostart {
        p.say(Say::AutostartYes);
    }
    // In a hand it can do nothing else, but go. And just past the reeds it hears nothing before it is at the pond.
    let deaf = p.held() || p.doing() == "leave" && p.gone().is_some();
    match p.doing() {
        "sign" | "held" | "react" | "snap" | "carry" | "drop" | "midnight" | keepy::NAME | descend::NAME | together::BALK => {}
        // Carried to the edge of the screen it comes out again for that, and goes back there when it is done.
        "edge" => p.recall(),
        _ => p.brain.owes = None,
    }
    if p.brain.wish.is_some() && matches!(p.doing(), keepy::NAME | descend::NAME) {
        p.touches.push(Touch::Away);
    }
    if !deaf || matches!(p.brain.wish, Some(Wish::Quit | Wish::Hide)) {
        if let Some(w) = p.brain.wish.take() {
            p.brain.owes = None;
            if let Some(a) = grant(p, w) {
                // (What is bought is bought.)
                let once = matches!(w, Wish::Grow(line) if line >= crate::menu::id::BUY);
                p.brain.owes = (!once && (p.sign.is_some() || matches!(w, Wish::Sign(_)) || a.name() == together::BALK)).then_some(w);
                // Quiet company is nothing to be played to its end: bedtime and all the rest may cut in.
                p.brain.asked = a.name() != "brood";
                return Some(a);
            }
        }
    }
    // Who is at the pond is at the pond, whatever has cut in.
    if p.gone().is_some() && !matches!(p.doing(), "leave" | "away" | "back") {
        return Some(Box::new(away::Away::new()));
    }
    // It was woken tonight, it is still up, and somebody is kind to it. (Touched in its sleep it sleeps on.)
    let up = t < p.brain.up_until || p.brain.tired.is_some() && t - p.brain.up_until < HOUR;
    if std::mem::replace(&mut p.brain.cares, p.mood.cares) != p.mood.cares && up && night(&p.settings, &p.now) {
        p.stay_up();
    }
    if let Some(a) = new_year(p) {
        return Some(a);
    }
    if let Some(a) = aide::begins(p) {
        return Some(a);
    }
    // Sent to bed, it does not play its game to the end first. (A meal it may finish, and whatever else takes seconds.)
    let enough = p.brain.to_bed && !p.held() && (matches!(p.doing(), "rope" | "catch" | "sit" | aide::NAME | together::BALK) || p.together().is_some());
    if !enough && (p.busy() || matches!(p.doing(), "react" | "carry" | "drop" | "egg")) {
        // Past its hour, too: when they are done with it, it waits for a quiet moment once more.
        if let Some(since) = &mut p.brain.tired {
            *since = t;
        }
        return None;
    }
    // Before anything else people see what the hours have done to it, even if it is time for bed by now. (If it has to be back
    // on its egg first, or if that is about to open: afterwards.)
    let sits = p.holds() || p.brooding().is_none_or(|left| left > 0.0 && p.doing() == "brood");
    if p.brain.wilts && !p.world.typing && !p.world.hush && !p.hidden && sits {
        (p.brain.wilts, p.mood.minds) = (false, false);
        if p.brooding().is_some() || p.hides() || p.holds() {
            // It stays where they have put it, and shows it from there.
            p.pines.begin(&p.mood, p.holds());
        } else if let Some(a) = gloom::misses(p) {
            return Some(a);
        }
    }
    if p.bedtime() {
        return to_bed(p);
    }
    (p.brain.tired, p.brain.to_bed) = (None, false);
    if p.asleep() || p.hidden || p.world.hush {
        return None;
    }
    // Its hour has come, but tonight it sees the old year out. They hear of that once, as soon as they have a moment. (Not in quiet company.
    // And whoever just comes back hears that, and no hello besides. But if it had a sign up for them meanwhile, they hear about that first.)
    let owes = p.sign.as_ref().is_some_and(|s| s.owes());
    let eve = p.now.hour >= EVE && night(&p.settings, &p.now) && p.sees_it_in() && p.brooding().is_none() && !owes;
    if eve && p.brain.watch != p.now.date() && quiet < THERE && !p.world.typing && t - p.brain.spoke > HINT && p.mood.band() >= Band::Low {
        p.brain.watch = p.now.date();
        if p.settings.talk {
            p.say(Say::Watch);
            p.brain.spoke = t;
        }
    }
    // With a sign in its wings it stands beside its egg until it may put that down.
    if let Some(left) = p.brooding().filter(|_| !p.holds()) {
        if p.doing() != "brood" {
            return Some(Box::new(Brood::again()));
        }
        // Time is up. Is there somebody to see what is in the egg?
        if left <= 0.0 && quiet < THERE && !p.world.typing {
            p.hatches();
        }
        return None;
    }
    if p.doing() == "brood" {
        return None;
    }
    // (Out of its hiding place it does not leap onto what they are writing.)
    if p.mood.band() == Band::Gloom && p.doing() != "gloom" && !(p.world.typing && p.hides()) {
        return if p.comes_out() { None } else { Some(Box::new(Gloom::new())) };
    }
    if !p.hides() && p.mood.made_up() {
        return Some(Box::new(trip::MadeUp::new()));
    }
    if let Some(secs) = p.sign.as_ref().and_then(|s| s.stood_in(quiet)).filter(|_| !p.world.typing) {
        p.brain.absent = 0.0;
        return Some(Box::new(sign::Play::report(secs)));
    }
    if let Some(a) = daily::urge(p) {
        return Some(a);
    }
    let mute = t - p.brain.spoke < silence(p.mood.band()) * MINUTE;
    let back = quiet < 5.0 && p.brain.absent > 600.0 && !p.world.typing && p.doing() != "gloom";
    // (A film may end when nobody is there. Then a sign that says so stays up; and when they are back that has its own word for them, now.)
    let out = p.sign.as_ref().is_some_and(|s| s.stands_in() || s.stays() && s.text() < sign::LEAVING && quiet >= 5.0);
    if back || !out && full.is_some_and(|f| t - f > 5.0 * MINUTE) {
        let absent = if back { std::mem::take(&mut p.brain.absent) } else { 0.0 };
        // It does not put its board for the new year down for that: it greets them from there.
        if p.holds() && p.sees_it_in() {
            let says = if back { Say::Returned } else { Say::ShowOver };
            return Some(Box::new(sign::Hold::back((!mute && p.settings.talk).then_some(says))));
        }
        return Some(Box::new(if back { meet::Hello::again(absent) } else { meet::Hello::show_over() }.mute(mute)));
    }
    if p.doing() == "idle" {
        finds(p);
    }
    // What it has for them, to say or to give, waits until they are here and it has nothing else to do. (After quiet
    // company that has to wait like its hints: see `hatches`.)
    let idle = matches!(p.doing(), "idle" | "low") && p.words().is_none() && !p.worn.iter().flatten().any(|w| w.waits()) && (t >= p.brain.hint || p.skew != 0.0 && p.memory.grow.young);
    if !idle || quiet >= 5.0 || p.world.typing || night(&p.settings, &p.now) {
        return None;
    }
    // What day it is they hear with its first hello. But there is none when it gets out of its bed with them there. (Its
    // days begin at five. In the time machine it does only what people have asked for.)
    let may = !mute && p.now.hour >= 5 && p.skew == 0.0 && !p.young();
    if may && meet::Feast::today(p.now, &p.memory).is_some() {
        return Some(Box::new(meet::Hello::great_day()));
    }
    // It may have come home at night, or to an empty chair.
    if p.memory.gift.is_some() {
        return Some(Box::new(trip::Give::new()));
    }
    // It has grown, it has something, something is brought.
    if p.doing() == "idle" && p.mood.band() >= Band::Calm {
        // (In the time machine it may be small again: that is all there is to see of it there.)
        if let Some(a) = if p.skew == 0.0 { crate::grow::due(p).or_else(|| crate::town::due(p)) } else { super::acts::molt::due(p) } {
            return Some(a);
        }
    }
    // What was funny when they did something together on another day: that comes a minute after they have met.
    let tells = p.settings.talk && t - p.brain.spoke > HINT && p.now.hour >= 5 && p.skew == 0.0;
    if tells && p.doing() == "idle" && p.mood.band() >= Band::Calm {
        return together::tale(p);
    }
    None
}

/// The year turns, and somebody is there: it tears the last page off its calendar and says so, once. If it is in bed it
/// gets up for that. If they have their hands full just then, with it or with something else, it waits until they have a
/// moment. Whoever was not there at all sees it when they meet for the first time in the new year.
fn new_year(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (today, w) = (p.now.date(), p.world);
    let turns = festival(p.now) == Some(Say::Midnight);
    let night = turns || p.brain.missed == today && p.now.minutes() < LATE;
    // The old page still hangs there.
    let late = year::late(p.now, &p.memory);
    let mut told = p.brain.new_year == today;
    if !late && (told || !night) {
        return None;
    }
    // As long as it holds up a sign that says so, they are not there.
    let out = p.sign.as_ref().is_some_and(|s| s.text() < sign::LEAVING);
    let there = (w.quiet < THERE || p.press != Press::None) && !out && !p.hidden;
    if !there || p.brooding().is_some() || p.gone().is_some() || p.mood.band() <= Band::Sad {
        return None;
    }
    if let Some(now) = p.words() {
        // It may have been its greeting; else that comes first.
        if lines(Say::Midnight).iter().any(|l| l.0 == now) {
            p.brain.new_year = today;
        } else if turns {
            p.brain.missed = today;
        }
        return None;
    }
    told |= !p.settings.talk;
    let sleeps = p.doing() == "sleep";
    if w.typing || w.hush || p.busy() || matches!(p.doing(), "react" | "carry" | "drop" | "egg") {
        // (Nor does it get up again later on, only for that.)
        if turns && !sleeps {
            p.brain.missed = today;
        }
    } else if sleeps {
        if turns && !told {
            p.stay_up();
        }
    } else if late && year::hangs(p) {
        if night || !p.bedtime() {
            // That is its greeting, too.
            p.brain.absent = 0.0;
            let says = if night { Say::Midnight } else { Say::NewYear };
            // Its board for the new year it puts away only for a moment. If a finger cuts in, it does not forget that. Whoever has come with
            // the time machine sees all of that night: it takes the board out by itself.
            let mut board = p.sees_it_in() || p.sign.as_ref().is_some_and(|s| s.text() == sign::NEW_YEAR);
            if let Some(b) = p.before.as_mut().filter(|_| turns && p.sign.is_none()) {
                (board, b.shows) = (true, b.sign != Some(sign::NEW_YEAR as u8));
            }
            if board {
                (p.brain.owes, p.brain.no_slip) = (Some(Wish::Sign(sign::NEW_YEAR as u8)), p.now.unix + 600.0);
            }
            return Some(Box::new(year::Midnight::new(turns, (!told).then_some(says)).board(board)));
        }
    } else if night && !told && (!late || year::cramped(p)) {
        // There is no room for a calendar, or somebody has cut in when the page was off.
        p.brain.new_year = today;
        p.say(Say::Midnight);
    }
    None
}

/// Its hour has come. It does not drop everything, nor its bed onto somebody's work: it yawns three times, and then it
/// waits until nobody needs the place for a moment. None: not yet, or it is in bed already.
fn to_bed(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (t, quiet) = (p.now.unix, p.world.quiet);
    let nap = t < p.brain.nap_until;
    if p.asleep() {
        (p.brain.tired, p.brain.to_bed) = (None, true);
        if !nap {
            p.memory.quiet = 0.0;
        }
        return None;
    }
    // Nobody can see it go to bed; but a nap is what people have asked for.
    if p.world.hush && !nap {
        p.brain.tired = None;
        return None;
    }
    if p.brain.tired.is_none() {
        (p.brain.tired, p.brain.yawns) = (Some(t), 0);
    }
    let since = p.brain.tired.unwrap_or(t);
    // Home from the pond in the middle of the night it goes on tiptoe; and why yawn if there is nobody.
    let late = p.memory.home > 0.0 && t - p.memory.home < 10.0 * MINUTE;
    let now = nap || p.brain.to_bed || late || p.hidden || quiet > 300.0 || t - since > PATIENCE * MINUTE;
    // Nobody needs the place at the moment, nor thinks about its menu.
    let rests = quiet >= REST && t - p.brain.menu > READS;
    // Behind the edge of the screen it is in nobody's way: there it waits, and comes out when there is room for its bed.
    if p.hides() && !p.hidden {
        if now || rests {
            p.comes_out();
        }
        return None;
    }
    if now {
        return Some(Box::new(Sleep::new("")));
    }
    // First the egg opens, if it sits on one and somebody is there.
    if p.brooding().is_some() {
        if p.doing() != "brood" || quiet < THERE && !p.world.typing {
            p.hatches();
        }
        return None;
    }
    // Without any heart left it does not yawn at people.
    if p.brain.yawns < YAWNS && p.mood.band() != Band::Gloom {
        // What it has just begun may come to its end; what has none (a doze, a long squat) may not.
        let free = p.doing() == "idle" || p.brain.yawns == 0 && t - since > MINUTE && p.doing() != "edge";
        if !free || t - p.brain.yawned < 5.0 {
            return None;
        }
        (p.brain.yawns, p.brain.yawned) = (p.brain.yawns + 1, t);
        if p.brain.yawns == 2 && p.settings.talk && !p.world.typing && t - p.brain.spoke > silence(p.mood.band()) * MINUTE {
            p.say(Say::Sleepy);
        }
        return gesture::by_name("yawn");
    }
    rests.then(|| Box::new(Sleep::new("")) as Box<dyn Act>)
}

/// It had lost all heart, and they want something with it. That is a kindness by itself, whatever comes of it.
fn heartens(p: &mut Pet) {
    if p.mood.level <= 0.0 {
        p.mood.care(Care::Answer, p.now);
    }
}

/// It was about to go, and they keep it here: without a kindness it would only put its bundle down and take it up again. (The
/// button under its words has counted as an answer already.)
fn stays(p: &mut Pet) {
    heartens(p);
    p.touches.push(Touch::Stay);
}

/// Here it is. Out of hiding it comes out of nothing, whatever it was doing behind the curtain.
fn called(p: &mut Pet) -> Box<dyn Act> {
    if p.hidden {
        // The pose of this moment, which is drawn now, and the one it grows from.
        (p.pose.size, p.plain.size) = (0.0, 0.0);
    }
    if p.doing() == "bye" {
        // It stays: that was no goodbye.
        p.bubble.hush();
    }
    Box::new(meet::Hello::again(0.0))
}

/// People asked for something. None: nothing to do for it, or it is done already.
fn grant(p: &mut Pet, w: Wish) -> Option<Box<dyn Act>> {
    let t = p.now.unix;
    let out = p.gone().is_some();
    if w == Wish::SignDown {
        // (Also while it has only put it away to tear the last page off its calendar.)
        p.brain.board = false;
        if p.doing() == "midnight" {
            p.touches.push(Touch::Bare);
        }
    }
    // Still in its shell, or just coming out: the wish waits until it can stand, and that is soon.
    if p.doing() == "egg" && !matches!(w, Wish::Quit | Wish::Hide | Wish::Show) {
        p.brain.wish = Some(w);
        p.touches.push(Touch::Out);
        return None;
    }
    // The menu may have been open while it went or came home. What was meant for it here reaches it there.
    let w = match w {
        Wish::Eat(_) if out => Wish::Snack,
        Wish::Sit | Wish::SitOn(_) | Wish::Stay | Wish::Rope | Wish::Catch | Wish::Do(_) | Wish::Grow(_) | Wish::Town(_) | Wish::Bed | Wish::Up | Wish::Quiet(_) | Wish::Sign(_) | Wish::SignDown | Wish::Copy if out => Wish::Call,
        Wish::Up if p.doing() == "leave" => Wish::Stay,
        Wish::Snack if !out => Wish::Eat(Wish::ANY),
        Wish::Call | Wish::Write(_) | Wish::Lamp if !out => Wish::Show,
        Wish::Enough if p.brooding().is_none() => Wish::Show,
        Wish::SignDown if !p.holds() => Wish::Show,
        w => w,
    };
    // In bed it gets up first: what they want with it waits for that.
    if p.doing() == "sleep" && w.rouses() {
        if p.hidden {
            p.ask(Ask::Show);
        }
        p.stay_up();
        p.brain.wish = Some(w);
        return None;
    }
    // They had sent it to bed, and have thought better of it.
    if p.brain.to_bed && matches!(w, Wish::Rope | Wish::Catch | Wish::Do(_) | Wish::Grow(_) | Wish::Town(_) | Wish::Sit | Wish::Quiet(_) | Wish::Sign(_)) {
        p.stay_up();
    }
    let show = matches!(p.doing(), "bye");
    if p.hidden && !matches!(w, Wish::Quit | Wish::Hide | Wish::Show | Wish::Bed | Wish::Stay | Wish::Copy) {
        p.ask(Ask::Show);
    }
    // They are looking for it, and it was hiding: it does not go back there.
    if w == Wish::Show {
        p.memory.edge = 0;
    }
    // Behind the edge of the screen there is no room for any of that. First it jumps out.
    if matches!(w, Wish::Eat(_) | Wish::Rope | Wish::Catch | Wish::Do(_) | Wish::Grow(_) | Wish::Town(_) | Wish::Sit | Wish::SitOn(_) | Wish::Quiet(_) | Wish::Sign(_) | Wish::Show | Wish::Up) && p.comes_out() {
        p.brain.wish = Some(w);
        return None;
    }
    // What it was just saying belongs to what it was doing. (If they have answered that, the button stays pressed for a moment.)
    if matches!(w, Wish::Eat(_) | Wish::Rope | Wish::Catch | Wish::Do(_) | Wish::Grow(_) | Wish::Town(_)) && p.bubble.then() != Some(w) {
        p.bubble.hush();
    }
    match w {
        Wish::Quit | Wish::Hide => {
            let then = if w == Wish::Quit { Ask::Quit } else { Ask::Hide };
            // Asked twice, or nobody would see it wave: at once.
            if show || out || p.hidden || p.asleep() || p.doing() == "egg" || p.held() {
                p.pointer(Pointer::Lost);
                p.ask(then);
                return None;
            }
            Some(Box::new(meet::Bye::new(then)))
        }
        Wish::Show => {
            p.ask(Ask::Show);
            if p.doing() == "leave" {
                // They call it back.
                stays(p);
            }
            // Called while it is still waving goodbye, it stays.
            let stands = !p.hidden && (p.busy() && !show || p.holds());
            if out || p.asleep() || stands || p.doing() == "egg" { None } else { Some(called(p)) }
        }
        Wish::Call | Wish::Write(_) | Wish::Snack | Wish::Lamp => {
            let late = night(&p.settings, &p.now);
            let trip = p.memory.trip.as_mut()?;
            let answer = match w {
                Wish::Call => Some(trip.call(t, late, &mut p.rng)),
                Wish::Write(k) => {
                    trip.write(k, t, &mut p.rng);
                    None
                }
                Wish::Snack => {
                    trip.feed();
                    None
                }
                _ => {
                    trip.light();
                    None
                }
            };
            p.touches.push(Touch::Pond(w, answer));
            p.ask(Ask::Save);
            None
        }
        Wish::Sit => Some(Box::new(Sit::new())),
        Wish::SitOn(sat) => Some(Box::new(Sit::again(sat))),
        Wish::Stay => {
            stays(p);
            None
        }
        Wish::Quiet(k) => {
            // They would like its company: that is kind, and does it good if it has lost all heart.
            p.mood.care(Care::Sit, p.now);
            // On the clock in front of them: from 15:10 half an hour is until 15:40.
            let after = |minutes: f64| ((t / MINUTE).floor() + minutes) * MINUTE;
            let long = [30.0, 60.0, WOKEN][k.min(2) as usize];
            if night(&p.settings, &p.now) {
                // It stays up for that; for the rest of the day means as long as it is up at all.
                p.memory.quiet = after(long);
                p.stay_up();
                p.brain.up_until = p.brain.up_until.max(p.memory.quiet);
            } else {
                let bed = ((p.settings.bed + 1440 - p.now.minutes()) % 1440) as f64;
                p.memory.quiet = after(if k < 2 { long.min(bed) } else { bed });
            }
            p.ask(Ask::Save);
            (p.doing() != "brood").then(|| Box::new(Brood::new()) as Box<dyn Act>)
        }
        Wish::Enough => {
            p.hatches();
            None
        }
        Wish::Autostart => {
            (p.settings.autostart, p.brain.promised) = (true, true);
            p.ask(Ask::Autostart(true));
            p.ask(Ask::Save);
            None
        }
        Wish::Eat(food) => {
            let n = food::NAMES.len();
            let food = if (food as usize) < n { food as usize } else { p.bags.draw("food", n, &mut p.rng) };
            Some(Box::new(Feed::new(food as u8).cool(daily::cool(p))))
        }
        Wish::Sign(k) => {
            // Not to bed right after it.
            if p.bedtime() {
                p.stay_up();
            }
            if let Some(b) = p.before.as_mut().filter(|b| !b.shows) {
                b.sign = Some(k);
            }
            // (Back from another hour it has something to say about that, and not about its sign.)
            let mute = p.brain.jumped.is_some();
            Some(Box::new(sign::Play::fetch(p, k as usize).mute(mute)))
        }
        Wish::SignDown => {
            if let Some(b) = &mut p.before {
                b.sign = None;
            }
            Some(Box::new(sign::Play::stow(None, true)))
        }
        Wish::Copy => {
            p.ask(Ask::Copy);
            None
        }
        Wish::Rope => Some(together::asked(p, Box::new(Rope::new(true)))),
        Wish::Catch => Some(together::asked(p, Box::new(Catch::new()))),
        Wish::Do(k) => together::by_number(k as usize).map(|a| together::asked(p, a)),
        Wish::Grow(line) => crate::grow::grant(p, line),
        Wish::Town(line) => crate::town::grant(p, line),
        Wish::Bed => {
            if p.doing() == "leave" {
                stays(p);
            }
            p.sent_to_bed();
            None
        }
        Wish::Up => {
            p.stay_up();
            // It is up already.
            if p.asleep() || p.busy() { None } else { Some(called(p)) }
        }
    }
}
