//! Reading. It is a book out of which things stand up; people turn the pages, and it takes all of it for real. It eats from the paper
//! corn, the paper moon sends it to sleep, and in the end the fish gets it. The pages look at us, and it sits behind them: so all that
//! it sees is upside down, and that is how it reads it out.
//!
//! Its corner is bitten once more every time, also in the book that it reads by itself (`toys::book`).
//!
//! `leaves` is the paper and the hand that turns it, `pages` what it does about each of them, `ends` how the book has the last word,
//! `balks` how it would rather not, `after` the ribbon that is left on it, the next day, and reading for itself.
use super::nudge::{Nudge, Wait};
use super::{Both, Deed, NONE};
use crate::acts::{Act, Ctx, Flow, Reach, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::mien;
use crate::pet::Means;
use crate::pose::Pose;
use crate::props::popup::{self, Book, Card};
use crate::rig::{self, Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, hold, lerp};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

mod after;
mod balks;
mod ease;
mod ends;
mod leaves;
mod pages;

use ease::{back_out, face, put, sized, smooth, spot, turned, within};
use ends::End;
use leaves::{Leaves, MOST};

pub const DEED: Deed = Deed {
    name: "read",
    menu: "读书",
    far: |p| if p.times > 0 { format!("（第 {} 页）", p.far) } else { "（它说看完了）".into() },
    lesson: true,
    feels: ["在看书，书也在看我", "正读书，字都坐好了"],
    says: &[
        ("read.ready", &["从前。……后面你翻。", "坐好，要开始了。", "字都到齐了。", "我念，你翻。"]),
        ("read.nudge", &["翻页归你。", "帮我翻一页。", "翅膀翻不动。", "这页在等你。"]),
        ("read.umbrella", &["碗。下雨的时候用。", "一个碗，带把手。", "小船，把手朝上。", "勺子，请客用的。"]),
        ("read.smile", &["它哭了，哭得真开心。", "他的嘴长在头上。", "嘴角都掉下去了。", "不高兴，脸还是圆的。"]),
        ("read.six", &["九。不信你倒着看。", "九，弯得很像六。", "九个。我数过。", "这个字低着头。"]),
        ("read.tophat", &["杯子。戴在头上的。", "花盆，还没种花。", "一个盆，边挺宽。", "锅，煮什么都行。"]),
        ("read.corn", &["后来没有了。", "书里的玉米，有点纸味。", "缺口是风咬的。", "这页画得最好。"]),
        ("read.sun", &["天亮得真快，就一页。", "没睡。这段很静。", "我没睡，我在背。", "夜里只有一页厚。"]),
        ("read.fish", &["是鱼先动的嘴。", "它舍不得我。", "这页会咬人，记一下。", "鱼也想听。"]),
        ("read.hat", &["它被我吃了。", "新帽子，有点湿。", "里面挺大，能住。", "这章叫《帽子》。"]),
        ("read.done", &["看完了。封面很好看。", "看完了，书也累了。", "都看了，图也看了。", "看完了。结尾很厚。"]),
        ("read.lay", &["别翻。这页我包了。", "这页没什么好看的。", "这页归我暖着。", "垫着也算看书。"]),
        ("read.stuck", &["哦，粘住了。", "两页是一家的。", "少看一页，省眼睛。", "跳过的那页，我背过。"]),
        ("read.blow", &["看完了。风看的。", "风翻的，我听的。", "一口气看完，真的。", "书自己会翻，省事。"]),
        ("read.roof", &["不读。下雨了。", "书是用来住的。", "屋顶，刚装好。", "里面有人，请敲门。"]),
        ("read.out", &["我出去了。书在这儿。", "这里只有书和脚。", "它在看我，别打扰。", "书在，我不在。"]),
        ("read.no", &["不看，字太小。", "我看图，字看我。", "不识字。……我认识图。", "书还没睡醒。"]),
        ("read.next", &["昨天那页，我记得是白的。", "书说它也想我了。", "我念到哪，书就到哪。", "昨天读到哪了，问书吧。", "我今天很立体。", "昨天那本，结局是我赢。"]),
    ],
    ends: &["hat", "rise", "page"],
    rare: &["owl"],
    low: 0.50,
    balks: &[("read.roof", || Box::new(balks::Balk::new(balks::How::Roof))), ("read.out", || Box::new(balks::Balk::new(balks::How::Out))), ("read.cover", || Box::new(balks::Balk::new(balks::How::Cover)))],
    seen: yawns,
    mark: Some((1200.0, || Box::new(after::Ribbon::default()))),
    next: Some(|| Box::new(after::Next::default())),
    alone: Some(|| Box::new(after::Alone::default())),
    along: Some(|| Box::new(after::Along::default())),
    new: |with| Box::new(Read::new(with)),
    ..NONE
};

/// The word alone makes it yawn.
#[optimize(size)]
fn yawns(p: &mut Pose, t: f32, k: f32, _: f32) {
    let (wide, tired) = (hold(t - 0.12, 1.25, 0.35, 0.30) * k, smooth(1.0, 1.6, t) * k);
    mien::SLEEPY.on(p, tired);
    mien::YAWN.on(p, wide);
    p.head.x += 0.26 * wide - 0.14 * tired;
    p.squash += 0.06 * wide - 0.06 * tired;
    p.curious *= 1.0 - k;
}

/// The open book stands before it, its middle here, and leans back so far: further, and nobody sees what is on the pages; less, and it
/// hides the face behind it.
const MIDDLE: Vec3 = vec3(0.0, 0.30, 0.98);
const LEANS: f32 = 0.70;
/// How far its halves are bent up; how much larger it is than the one it reads by itself; and on a phone once more so much.
const OPEN: f32 = 0.10;
const LARGE: f32 = 1.40;
const PHONE: f32 = 1.2;
/// The first ones of these are only drawn; which two of them it is this time?
const FLAT: [(Card, &str); 4] = [(Card::Umbrella, "umbrella"), (Card::Smile, "smile"), (Card::Six, "six"), (Card::Hat, "tophat")];

/// What is on a page.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Leaf {
    /// Before the first one there is nothing but the beginning.
    Fly,
    /// One of `FLAT`.
    Flat(usize),
    Corn,
    Sun,
    Moon,
    /// It and them, side by side. It has not put that in there.
    Pair,
    Fish,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// It shoves the book out from under itself, turns round and sits down behind it.
    Comes,
    /// They turn the pages.
    Reads,
    /// Nobody does: it blows.
    Blows,
    /// It shuts the book, tastes it, and sits down on it.
    Shuts,
    /// What is in there does not like that.
    Ends,
    /// It gets up, and the book is gone.
    Leaves,
}

/// What it does in the middle once in a round.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mid {
    None,
    /// It throws itself on the page: nobody is to turn that one.
    Lay,
    /// It helps, and two leaves go at once.
    Stuck,
    /// It falls asleep over its own reading.
    Doze,
}

/// A page stays open for so long before the wind comes and it is the turn of the last one: nobody reads for ever.
const LONG: f32 = 44.0;
/// So long the fish holds on, whatever they do; and when nobody comes to help.
const BITES: f32 = 1.2;
const LETS: f32 = 6.0;

pub struct Read {
    both: Both,
    part: Part,
    /// Seconds since this part has begun, and since all of it has: by its own clock, which stands still while it looks askance (see
    /// `flies`). And how far that has gone on in this step.
    u: f32,
    t: f32,
    dt: f32,
    /// It turns to this side; the cross is on that one; and so much larger the book is where people have only fingers.
    side: f32,
    cross: f32,
    big: f32,
    /// So wide is the screen (duck units); so far it has to go when the book comes, that all of it is on that; and so far it still has to
    /// go because the screen has become another one since.
    wide: f32,
    way: f32,
    off: f32,
    /// They have pressed the book while it was shut, or after its last page: that does not wait any longer.
    snaps: bool,
    pages: Vec<Leaf>,
    leaves: Leaves,
    wait: Wait,
    /// The corner waves: seconds since it began to.
    waves: f32,
    /// The page that is open, for how long, and which of them it has seen before.
    page: usize,
    on: f32,
    seen: [bool; MOST + 1],
    /// How far what is on each page has come up: 0 to 1. And how far it has turned the drawing on it, to where that is the right way up
    /// for whoever sits behind the book.
    up: [f32; MOST + 1],
    spun: [f32; MOST + 1],
    /// It has said how this goes.
    greeted: bool,
    /// It has read this one out; and seconds since it last did.
    told: bool,
    talks: f32,
    /// How often it has fallen asleep over the moon, and woken up again.
    nights: u32,
    /// The corn has been tasted.
    ate: u32,
    mid: Mid,
    /// Seconds since that has begun, since the page has gone over with it, and since another one has woken it.
    mids: f32,
    rolled: f32,
    woken: f32,
    /// Seconds since they have turned the page that the fish is on: it holds on to it for a while.
    over: f32,
    /// Seconds since the fish has let go of it.
    loose: f32,
    /// So many pages they have turned; seconds since their last hand; nobody has come at all.
    turned: u32,
    idle: f32,
    alone: bool,
    /// The wind turns the rest of them.
    hurry: bool,
    /// It has had its bite out of the corner of the book.
    corner: bool,
    end: End,
    /// What it looked like when something else began, and since when it goes over from there to that.
    from: Pose,
    last: Pose,
    fade: f32,
    grip: f32,
    show: Show,
    /// Where it stood as a thing of paper; and how far it has gone on the tips of its toes.
    stood: Affine3A,
    gone: f32,
    packs: f32,
}

/// All that there is to see besides the duck.
#[derive(Clone, Copy, Default)]
struct Show {
    book: Option<Book>,
    /// The pages are to be seen, and what is on them.
    open: bool,
    /// The fish: how far its mouth is open, and its tail. And the bubble that it blows: so large.
    fish: [f32; 2],
    bubble: f32,
    /// What a wing has to do now, if it does not hold the edge of the book: where on the stage, and how far it has got there.
    hands: [(Vec3, f32); 2],
    /// So much corn sticks out from between two leaves.
    crumb: f32,
    /// The ribbon in the book has caught on its tuft: how far it has got there, and how far its other end has come out of the book.
    band: Option<[f32; 2]>,
    ends: ends::Show,
}

impl Read {
    #[optimize(size)]
    pub fn new(with: &str) -> Self {
        Read {
            both: Both::new("read", with),
            part: Part::Comes,
            u: 0.0,
            t: 0.0,
            dt: 0.0,
            side: 1.0,
            cross: 1.0,
            big: LARGE,
            wide: 0.0,
            way: 0.0,
            off: 0.0,
            snaps: false,
            pages: Vec::new(),
            leaves: Leaves::default(),
            wait: Wait::default(),
            waves: 9.0,
            page: 0,
            on: 0.0,
            seen: [false; MOST + 1],
            up: [0.0; MOST + 1],
            spun: [0.0; MOST + 1],
            greeted: false,
            told: false,
            talks: 9.0,
            nights: 0,
            ate: 0,
            mid: Mid::None,
            mids: 9.0,
            rolled: 9.0,
            woken: 9.0,
            over: -1.0,
            loose: -1.0,
            turned: 0,
            idle: 0.0,
            alone: false,
            hurry: false,
            corner: false,
            end: End::Hat,
            from: Pose::default(),
            last: Pose::default(),
            fade: 9.0,
            grip: 0.0,
            show: Show::default(),
            stood: Affine3A::IDENTITY,
            gone: 0.0,
            packs: 0.0,
        }
    }
    /// Which pages there are this time, where it sits, how large the book is.
    #[optimize(size)]
    fn begins(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        let names = FLAT.map(|f| f.1);
        let first = self.both.pick(c, "read.flat", &names);
        let mut other = self.both.pick(c, "read.flat", &names);
        if other == first {
            other = (first + 1) % names.len();
        }
        self.pages = vec![Leaf::Fly, Leaf::Flat(first), Leaf::Corn, Leaf::Sun, Leaf::Moon, Leaf::Flat(other), Leaf::Fish];
        if past.step >= 5 {
            self.pages.insert(6, Leaf::Pair);
        }
        self.leaves = Leaves::new(self.pages.len() - 1);
        self.wait = Wait::new(past.times >= 2);
        // It has talked back just now, or it is tired: that will do for one round.
        let sulked = (0.0..8.0).contains(&(c.now.unix - c.memory.sulks.last)) || self.both.tired();
        let mids = [Mid::Lay, Mid::Stuck, Mid::Doze];
        let mid = self.both.pick(c, "read.mid", &["lay", "stuck", "doze"]);
        self.mid = if sulked { Mid::None } else { mids[mid] };
        if c.means == Means::Touch {
            self.big = LARGE * PHONE;
        }
        // Where there is room, it moves a little to where their hand is: the better they know each other, the closer it sits.
        let hand = c.hand.pointer.map_or(0.0, |p| (p.x - c.spot.x).signum());
        self.way = 0.12 * past.step.min(4) as f32 * hand;
        self.side = c.rng.sign();
    }
    /// All of it has to be on the screen: how far it has to go for that, and which side has room for the cross. That is so when it
    /// begins, and again when the screen has become another one, or people have turned their phone.
    fn fits(&mut self, c: &Ctx) {
        let [right, left] = [c.free(1.0), c.free(-1.0)];
        if (right + left - self.wide).abs() < 0.05 {
            return;
        }
        let late = std::mem::replace(&mut self.wide, right + left) > 0.0;
        // (The fish needs more room on the left: that is where its tail hangs.)
        const WIDE: [f32; 2] = [1.42, 1.74];
        let room = [right - WIDE[0], left - WIDE[1]];
        let way = if room[0] + room[1] < 0.0 { 0.5 * (room[0] - room[1]) } else { self.way.clamp(-room[1], room[0]) };
        // (In the upper right corner of a small screen the page has a button of its own.)
        self.cross = if right - way < 1.75 && left + way > 1.5 { -1.0 } else { 1.0 };
        (self.way, self.off) = if late { (0.0, way) } else { (way, 0.0) };
    }
    fn goes(&mut self, part: Part) {
        (self.part, self.u) = (part, 0.0);
        self.cut();
    }
    /// Something else begins: it goes over to that from what it looks like now.
    fn cut(&mut self) {
        (self.from, self.fade) = (self.last, 0.0);
        // (Once round is not at all.)
        self.from.roll = (self.from.roll + PI).rem_euclid(TAU) - PI;
    }
    /// How often they have read it, with the bite it has just taken.
    #[inline(never)]
    fn times(&self, c: &Ctx) -> u32 {
        self.both.past(c).times + self.corner as u32
    }
    /// The open book before it; `bent`: so much further back it leans.
    fn opened(&self, times: u32, bent: f32) -> Book {
        let size = self.big;
        Book { place: Book::at(MIDDLE * vec3(1.0, size / LARGE, 1.0), turned(-LEANS - bent, 0.0, 0.0), size, OPEN), open: OPEN, times, look: Vec2::ZERO, shut: [0.0; 2] }
    }
    /// Is this place of the stage on the open book? A little beside it will do. (Not on its head: that is for stroking it.)
    fn on_book(&self, at: Vec2) -> bool {
        let k = self.big / LARGE;
        // (On a telephone there are buttons right under it.)
        let low = if k > 1.0 { -0.18 } else { -0.24 };
        at.x.abs() < 0.62 * k + 0.12 && (low..0.60 * k).contains(&at.y)
    }
    /// It is open before it, and they have it in their hands. All of it is read by then?
    fn open(&self) -> bool {
        self.show.open && matches!(self.part, Part::Comes | Part::Reads | Part::Blows)
    }
    fn read(&self) -> bool {
        self.loose >= 0.0 || self.part == Part::Blows && self.u > pages::LIES
    }
    fn turns(&self) -> bool {
        self.open() && !self.read()
    }
    /// A press at this place of the stage is for the book: also when that is still shut.
    fn presses(&self, at: Vec2) -> bool {
        if self.open() { self.on_book(at) } else { self.part == Part::Comes && self.show.book.is_some_and(|b| ends::covers(&b, at)) }
    }
    fn leaf(&self) -> Leaf {
        self.pages.get(self.page).copied().unwrap_or(Leaf::Fly)
    }
    /// Something is in the air, or on its way. That arrives first, also when somebody has poked the duck in the middle of it: it looks at
    /// them at once, but nothing hangs in the air while it does.
    fn flies(&self) -> bool {
        match self.part {
            Part::Comes | Part::Leaves => true,
            Part::Reads => self.on < 0.3 || self.rolled < pages::ROLLS || self.mids < pages::HELPED && self.mid == Mid::Stuck || (0.0..0.7).contains(&self.loose),
            Part::Blows => self.hurry,
            Part::Shuts => ends::SHUTTING.iter().any(|a| (a[0]..a[1]).contains(&self.u)),
            Part::Ends => self.end.flies(self.u),
        }
    }

    /// Their hand, and what the paper does about it.
    #[optimize(size)]
    fn hands(&mut self, c: &mut Ctx) {
        let mut leaves = std::mem::take(&mut self.leaves);
        let want = leaves.hand(c, &|at| self.turns() && self.on_book(at));
        if !self.turns() {
            leaves.drop();
            if c.touches.iter().any(|t| matches!(t, Touch::Down(p) if !self.both.wants(*p) && self.presses(*p))) {
                // Still shut, or read to its end: then it opens, or shuts, right now.
                self.snaps = true;
                c.sound(Sound::Tick, 1.35, 0.6);
            }
        } else if leaves.hand {
            self.idle = 0.0;
            if self.part == Part::Blows && !self.hurry {
                if pages::puffed(self.u) {
                    // All that air for nothing.
                    c.sound(Sound::Puff, 1.75, 0.5);
                    for x in [0.16, 0.34] {
                        c.fx.pop(Bit::Breath, vec2(x, 0.95), c.rng);
                    }
                }
                self.goes(Part::Reads);
                self.on = 9.0;
                // From here on it waits for them again.
                self.wait = Wait::new(true);
            }
        }
        let bitten = self.leaf() == Leaf::Fish && self.part == Part::Reads;
        if want != 0.0 && self.turns() && !self.hurry {
            if bitten {
                // It holds on to what it has for a while. Then a turned page is all it takes.
                if self.over < 0.0 {
                    self.over = 0.0;
                    c.sound(Sound::Rustle, 1.8, 0.6);
                    c.soft.kick(Node::Head, vec3(0.6, -0.8, 0.9));
                }
            } else if leaves.turn(want) {
                self.turned += 1;
                // (Whoever leaves in the middle has read so much with it all the same.)
                self.both.earn(c, (1.2 * self.turned as f32).min(6.0));
                if self.mid == Mid::Stuck && leaves.goal() == 2 && want > 0.0 {
                    self.mids = 0.0;
                } else if self.mid == Mid::Lay && self.mids < 9.0 {
                    (self.mid, self.mids, self.rolled) = (Mid::None, 9.0, 0.0);
                    self.cut();
                    c.sound(Sound::Whoosh, 1.2, 0.6);
                }
            }
        }
        // It helps: the next one it turns itself, before anybody has seen what is on that.
        if self.mid == Mid::Stuck && leaves.goal() == 2 && self.mids >= pages::HELPS && self.mids < pages::HELPED {
            leaves.turn(1.0);
        }
        // The wind.
        if self.hurry && self.turns() && leaves.goal() + 1 < self.pages.len() {
            leaves.turn(1.0);
        }
        // The corner waves twice, so that people see where to take it; it is never quite flat.
        let wave = hold(self.waves, 0.9, 0.1, 0.2) * (0.5 - 0.5 * (self.waves * 2.2 * TAU).cos());
        let hover = c.hand.pointer.map(|p| (p - c.spot) / c.unit).is_some_and(|p| self.on_book(vec2(p.x, -p.y)) && p.x > 0.0);
        leaves.bend(if !self.turns() || bitten && self.on < pages::BITTEN { 0.0 } else if hover { 0.45 } else { 0.16 + 0.72 * wave });
        if self.part == Part::Blows && !self.hurry {
            leaves.blown(pages::puffs(self.u));
        }
        leaves.step(c.dt);
        let [went, fell] = leaves.news();
        if went != 0.0 {
            let pitch = c.rng.range(1.45, 1.75);
            c.sound(Sound::Rustle, pitch, 0.75);
        }
        if fell != 0.0 {
            // It claps down, and the wind of it is felt behind the book.
            c.sound(Sound::Tick, 0.75, 0.45);
            c.soft.kick(Node::Tuft, vec3(1.6 * fell, 0.0, -1.2));
            c.soft.kick(Node::Head, vec3(0.0, 0.0, -0.35));
            self.waves = self.waves.max(0.0);
        }
        self.leaves = leaves;
    }
    /// What is on each page comes up when that is open, and lies down before it goes.
    #[optimize(size)]
    fn rises(&mut self, dt: f32) {
        let open = if matches!(self.part, Part::Reads | Part::Blows) && self.rolled > pages::ROLLS { Some(self.page) } else { None };
        for (i, up) in self.up.iter_mut().enumerate() {
            *up = if open == Some(i) { (*up + dt / 0.25).min(1.0) } else { (*up - dt / 0.12).max(0.0) };
        }
    }
    /// Reads this out, as soon as there is a pause for it. Once on each page.
    fn recites(&mut self, c: &mut Ctx, occasion: &str) {
        if !self.told && self.both.recite(c, occasion) {
            (self.told, self.talks) = (true, 0.0);
        }
    }
}

/// Sits down behind something, its feet straight ahead.
#[optimize(size)]
fn seat(p: &mut Pose, k: f32) {
    p.hips.y -= 0.07 * k;
    p.squash *= 1.0 - 0.07 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.03 * m, 0.03, 0.40) * k;
        f.pitch += 1.05 * k;
        f.yaw += 0.08 * k;
    }
}

impl Act for Read {
    fn name(&self) -> &'static str {
        "read"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn pads(&self) -> bool {
        self.turns()
    }
    fn pace(&self) -> f32 {
        let still = match (self.part, self.end) {
            (Part::Reads, _) => self.on > 3.0 && self.waves > 1.0 && self.leaves.rest() && self.fade > 0.3,
            // They look at each other, and there is no more to see than who blinks first.
            (Part::Ends, End::Hat) => (1.35..2.40).contains(&self.u),
            (Part::Ends, End::Rise) => (1.10..2.70).contains(&self.u),
            _ => false,
        };
        if still { crate::pace::USUAL } else { 60.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // (On a telephone the page has a button of its own beside its head.)
        let beside = if self.big > LARGE { 1.38 } else { 1.30 };
        let stop = self.both.step(c, vec2(beside * self.cross, 1.95), 2.5);
        if self.pages.is_empty() {
            self.begins(c);
        }
        self.fits(c);
        let goes = self.off * (1.0 - (-c.dt / 0.12).exp());
        self.off -= goes;
        c.walk.x += goes;
        let mut dt = if self.flies() { c.dt } else { self.both.dt(c) };
        if self.snaps && self.part == Part::Comes && !self.show.open {
            dt *= 3.5;
        }
        self.dt = dt;
        self.t += dt;
        self.u += dt;
        self.on += dt;
        self.fade += c.dt;
        self.talks += dt;
        self.waves += dt;
        self.idle += dt;
        self.mids += if self.mids < 9.0 { dt } else { 0.0 };
        self.rolled += dt;
        self.woken += dt;
        self.over += if self.over >= 0.0 { dt } else { 0.0 };
        self.loose += if self.loose >= 0.0 { dt } else { 0.0 };
        self.hands(c);
        self.rises(c.dt);
        c.pose.curious = 0.0;
        self.show = Show::default();
        self.grip = 0.0;
        let was = self.u - dt;
        match self.part {
            Part::Comes => self.comes(c, was),
            Part::Reads => self.reads(c, dt),
            Part::Blows => self.blows(c, was),
            Part::Shuts => self.shuts(c, was),
            Part::Ends => self.ends(c, was),
            Part::Leaves => self.leaves_us(c, was),
        }
        const OVER: f32 = 0.16;
        if self.fade < OVER {
            *c.pose = self.from.mix(c.pose, smooth(0.0, OVER, self.fade));
        }
        self.last = *c.pose;
        self.both.wear(c.pose);
        if stop || self.part == Part::Leaves && self.u > ends::GONE { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        self.both.packs(dt) | (self.packs < 0.32 && self.show.book.is_some())
    }
    fn reach(&self) -> [Reach; 2] {
        // The wings lie on its edges; or one of them is needed somewhere else.
        [0, 1].map(|i| {
            let (s, (at, k)) = ([1.0, -1.0][i], self.show.hands[i]);
            let grip = self.grip.max(k);
            let there = (k / grip.max(1e-3)).min(1.0);
            let edge = vec3(0.62 * self.big / LARGE * s, 0.52, 0.78);
            let points = (at - vec3(0.60 * s, 0.95, 0.10)).normalize_or(Vec3::Z);
            Reach { to: edge.lerp(at, there), along: vec3(0.4 * s, 0.9, 0.2).lerp(points, there), out: vec3(0.2 * s, 0.2, 1.0), round: 0.0, grip }
        })
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at) || self.presses(at)
    }
    fn rolls(&self, at: Vec2) -> bool {
        self.on_book(at) && (self.turns() || self.part != Part::Comes && self.leaves.rolls())
    }
    fn hides(&self, at: Vec2, _of: Option<Region>) -> bool {
        self.show.open && self.on_book(at)
    }
    fn room(&self) -> Room {
        // As much as each part of it needs: what does not fit is drawn a second time.
        let (side, up, down) = match (self.part, self.end) {
            (Part::Shuts, _) => (1.75, 3.0, 0.60),
            (Part::Ends | Part::Leaves, End::Hat) => (2.05, 3.50, 0.45),
            (Part::Ends | Part::Leaves, End::Page) => (1.75, 3.60, 0.45),
            (Part::Ends | Part::Leaves, End::Owl) => (2.40, 2.75, 0.45),
            _ => (1.75, 2.75, 0.45),
        };
        Room { left: side, right: side, up, down }
    }
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y + self.show.ends.high()
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
    #[optimize(size)]
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if let Some(b) = self.show.book {
            ends::shadow(c, body, cam, &b, 1.0 - smooth(0.0, 0.25, self.packs));
        }
        self.show.ends.ground(c, body, cam, 1.0 - smooth(0.0, 0.25, self.packs));
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        // Cut short: what stands up lies down first, and then the book is gone.
        let (down, gone) = (1.0 - smooth(0.0, 0.14, self.packs), 1.0 - smooth(0.10, 0.32, self.packs));
        if let Some(mut b) = self.show.book {
            b.place = sized(&b.place, gone.max(0.001));
            b.place.translation.y -= 0.25 * (1.0 - gone);
            // Its feet stay behind it, also when somebody draws it up by its head, and when that lifts it off the ground. (Later on it
            // sits on it.)
            if !matches!(self.part, Part::Ends | Part::Leaves) {
                b = b.before(rig, &[rig::Part::FootL, rig::Part::FootR], cam);
            }
            b.draw(rig, cam);
            self.draw_ribbon(rig, &b, gone, cam);
            if self.show.open {
                self.draw_pages(rig, &b, down, gone, cam);
            }
        }
        self.show.ends.draw(rig, self.big / LARGE * gone.max(0.001), 1.0 - down, cam);
    }
}

/// Where what is on a page stands when it is all the way up, on the stage; and how large it is there.
#[optimize(size)]
fn stands(leaf: Leaf) -> (Vec3, f32) {
    match leaf {
        Leaf::Corn => (vec3(0.86, 0.94, 1.02), 1.15),
        Leaf::Sun => (vec3(0.88, 1.40, 0.90), 1.0),
        Leaf::Moon => (vec3(-0.96, 1.38, 0.90), 1.30),
        _ => (vec3(0.0, 0.95, 1.05), 1.0),
    }
}

impl Read {
    /// The ribbon that marks the page: its end hangs out of the book all the time. In the end that catches on its tuft, and is drawn out
    /// of there.
    #[optimize(size)]
    fn draw_ribbon(&self, rig: &mut Rig, b: &Book, gone: f32, cam: &Cam) {
        let line = b.marker();
        let Some([mut there, mut out]) = self.show.band else {
            return popup::ribbon(rig, &line, 0.9 * after::HALF * gone, cam);
        };
        // Cut short it slips off the tuft, and is gone with the book that it still marks; or else it has come out of that, and goes on to
        // where it is worn from now on.
        let slips = smooth(0.0, 0.20, self.packs);
        if out > 0.0 { out = lerp(out, 1.0, slips) } else { there *= 1.0 - slips }
        if out >= 1.0 {
            return;
        }
        // From its stem down to the book, tight; and then its lower end flies up as well, before its face.
        let stem = spot(&rig.hook(rig::Hook::Crown), after::KNOT - rig.hook_rest(rig::Hook::Crown));
        let (to, low) = (line[6].lerp(stem, there), line[0].lerp(stem - Vec3::Y * 0.45 + Vec3::Z * 0.45, back_out(out)));
        // Down the side of its head and its belly, on the skin: a ribbon through its cheek is none. (Always the side that the book has it
        // on, however far somebody bends its head over to the other one.)
        let skin: Vec<Vec3> = rig.now(rig::Part::Skin, cam).collect();
        let wide = if self.end == End::Owl { 0.12 * self.side } else { 0.52 } * there * (1.0 - out);
        // Until it is caught it hangs out of the book as ever, and from there on it is drawn tight.
        let tight = smooth(0.0, 0.25, there);
        let mut line: [Vec3; 10] = std::array::from_fn(|i| {
            let u = i as f32 / 9.0;
            let mut p = to.lerp(low, u) + Vec3::X * (0.03 * (TAU * u + 9.0 * self.u).sin() * bump(u) + wide * bump(u.sqrt()));
            if i > 0 {
                let front = skin.iter().filter(|q| q.truncate().distance_squared(p.truncate()) < 0.014).fold(p.z, |z, q| z.max(q.z + 0.035));
                p.z = lerp(p.z, front, 1.0 - out);
            }
            let (k, along) = (((9 - i) * 6 / 9).min(5), (9 - i) as f32 * 6.0 / 9.0);
            line[k].lerp(line[k + 1], along - k as f32).lerp(p, tight)
        });
        // (The end with the two points is the one that is loose.)
        if tight < 0.5 {
            line.reverse();
        }
        popup::ribbon(rig, &line, after::HALF * lerp(0.9 * gone, 1.0, tight) * (1.0 - 0.7 * out), cam);
    }
    /// The pages, and what is on them. `down`: how much of what stands up is still up; `gone`: of all of it.
    #[optimize(size)]
    fn draw_pages(&self, rig: &mut Rig, b: &Book, down: f32, gone: f32, cam: &Cam) {
        let [left, right] = self.leaves.lie();
        let print = |rig: &mut Rig, at: &Affine3A| popup::card(rig, Card::Print, &within(at, Affine3A::from_translation(vec3(0.205, 0.0, 0.004))), cam);
        // On the right half: a drawing, or print. `up`: so much of it has come out of the paper; it is flat under a page.
        let right_half = |rig: &mut Rig, i: usize, at: Affine3A, up: f32| match self.pages.get(i).copied().unwrap_or(Leaf::Fly) {
            Leaf::Flat(k) if up > 0.02 => {
                let size = 1.38;
                popup::card(rig, FLAT[k].0, &within(&at, put(vec3(size, size, up), turned(0.0, 0.0, PI * back_out(self.spun[i])), vec3(0.205, 0.0, 0.016 * up))), cam);
            }
            Leaf::Flat(_) | Leaf::Fly => {}
            _ if up > 0.02 => print(rig, &at),
            _ => {}
        };
        // Of the left half x runs to the right as well: the same print, moved over.
        let left_half = |rig: &mut Rig, at: Affine3A| print(rig, &within(&at, Affine3A::from_translation(Vec3::X * -0.410)));
        left_half(rig, b.paper(-1.0, 0.0));
        let flying: Vec<(usize, f32)> = self.leaves.flying().collect();
        let first = flying.iter().map(|f| f.1).fold(1.0, |a: f32, b| a.min(b));
        right_half(rig, right.max(left), b.paper(1.0, 0.0), if flying.is_empty() { 1.0 } else { smooth(0.10, 0.30, first) });
        for (i, turn) in flying {
            b.leaf(rig, turn, 0.0, cam);
            if turn < 0.55 {
                right_half(rig, i, b.paper(1.0, turn), smooth(0.55, 0.30, turn));
            }
        }
        // (Behind the fish there is no other page. But that corner they can take hold of as well.)
        if first == 1.0 && (right < self.pages.len() - 1 || self.leaves.lift > 0.02) {
            b.leaf(rig, 0.0, self.leaves.lift, cam);
        }
        if self.show.crumb > 0.0 {
            // Pressed flat between two pages, on its side: until the upper one has come down one sees all of it, then only what sticks out.
            let deep = if self.leaves.over(1) >= 1.0 { -0.026 } else { 0.022 };
            let food = crate::props::food::Food::new(0);
            food.draw(rig, &within(&b.paper(-1.0, 0.0), put(vec3(1.20, 1.20, 0.10), turned(0.0, 0.0, 1.45), vec3(-0.40 + 0.20 * (1.0 - self.show.crumb), 0.08, deep))), food.after(0), cam);
        }
        for (i, leaf) in self.pages.iter().enumerate() {
            let up = self.up[i] * down;
            if up > 0.0 {
                self.draw_up(rig, b, *leaf, up, gone, cam);
            }
        }
    }
    /// What stands up on this page, `up` of the way.
    #[optimize(size)]
    fn draw_up(&self, rig: &mut Rig, b: &Book, leaf: Leaf, up: f32, gone: f32, cam: &Cam) {
        let k = ease::back_out(up);
        let fold = b.fold(0.0);
        let phone = self.big / LARGE;
        let (to, size) = stands(leaf);
        let at = fold.lerp(to, k);
        // Out of the fold it comes lying on its back.
        let place = |turn: f32| put(Vec3::splat((0.15 + 0.85 * k) * size * gone.max(0.01)), turned(-1.2 * (1.0 - k), 0.0, turn), at);
        let sway = 0.05 * (self.t * 2.1).sin();
        match leaf {
            Leaf::Corn => {
                popup::stick(rig, fold + vec3(0.10, 0.02, 0.0), at + vec3(-0.05, -0.17 * k, 0.0), cam);
                let corn = crate::props::food::Food::new(0);
                let mut at = place(-0.22 + sway);
                at.matrix3 = at.matrix3 * glam::Mat3A::from_diagonal(vec3(1.0, 1.0, 0.35));
                corn.draw(rig, &at, corn.after(3 * self.ate as usize), cam);
            }
            Leaf::Sun => {
                popup::stick(rig, fold + vec3(0.12, 0.05, 0.0), at + vec3(-0.08, -0.12 * k, -0.02), cam);
                popup::card(rig, Card::Sun, &(place(0.30 * (self.t * 1.3).sin())), cam);
            }
            Leaf::Moon => {
                // (Its stick stands further out than the others do: it is not to be before a sleeping face.)
                popup::stick(rig, spot(&b.paper(-1.0, 0.0), vec3(-0.36, 0.10, 0.0)), at + vec3(-0.10, -0.12 * k, -0.02), cam);
                popup::card(rig, Card::Moon, &place(-0.35 + 0.12 * (self.t * 1.6).sin()), cam);
            }
            Leaf::Pair => {
                for (what, x, own) in [(Card::Duck, -0.17f32, 0.0f32), (Card::Arrow, 0.19, 1.7)] {
                    let hop = 0.02 * (self.t * 3.0 + own).sin().max(0.0);
                    let at = spot(&b.place, vec3(x, 0.10, 0.07)).lerp(spot(&b.place, vec3(x, 0.17, 0.20)), k) + Vec3::Y * hop;
                    popup::stick(rig, spot(&b.place, vec3(x, -0.02, 0.06)), at - Vec3::Y * 0.12 * k, cam);
                    popup::card(rig, what, &put(Vec3::splat((0.2 + 0.8 * k) * 1.05 * phone * gone.max(0.01)), turned(-0.25 - 1.0 * (1.0 - k), 0.0, 0.0), at), cam);
                }
            }
            Leaf::Fish => self.draw_fish(rig, fold, k, gone, cam),
            _ => {}
        }
    }
    /// The fish. It has the beak between its jaws, one above and one below, and hangs on to that; or it is on its way there, or back into
    /// the book.
    #[optimize(size)]
    fn draw_fish(&self, rig: &mut Rig, fold: Vec3, k: f32, gone: f32, cam: &Cam) {
        let [gape, wag] = self.show.fish;
        let beak = rig.hook(rig::Hook::Beak);
        let tip = Vec3::from(beak.translation);
        let turn = 0.98 + 0.10 * wag;
        let size = (0.25 + 0.75 * k) * 1.30 * gone.max(0.01);
        // The place of its throat: its lips are a little further on.
        let way = Vec2::from_angle(turn);
        let at = fold.lerp(tip + vec3(0.03, -0.015, 0.012) - (way * 0.120 * size).extend(0.0), k);
        popup::stick(rig, fold + vec3(-0.03, 0.10, 0.03), at - (way * 0.20 * size).extend(0.03), cam);
        // (Its tail hangs before the pages, not behind them.)
        popup::fish(rig, &put(Vec3::splat(size), turned(-0.20, 0.0, 0.0) * turned(0.0, 0.0, turn), at), gape, 0.45 * wag, cam);
        if self.show.bubble > 0.01 {
            // All the air that does not get out of there: it does, beside the fish.
            let r = self.show.bubble * gone.max(0.01);
            popup::bubble(rig, tip + vec3(0.10 + 0.5 * r, 0.06 + 0.8 * r, 0.02), r, cam);
        }
    }
}

/// It shows its face over the edge of the book, and looks at them.
fn peeps(p: &mut Pose, k: f32) {
    face(p, &mien::SMILE, 0.0, 0.05, k);
}
