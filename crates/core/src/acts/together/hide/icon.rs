//! Shrunk to the size of an icon it sits among all the others, both its soles to us, with a name under it that says what it is not, and
//! keeps perfectly still. It does that in the middle of hide and seek, by itself when nobody looks, and beside people who work. And for
//! a while afterwards a hint comes up when their pointer rests on it, as on any icon.
use super::super::beside::Beside;
use super::super::clears;
use super::super::mark::{Mark, Near};
use super::things::{Cloud, Hand, CLOUD, THICK};
use super::{face, part, smooth};
use crate::acts::{Act, Ctx, Flow};
use crate::canvas::{ink, round_box, Canvas};
use crate::mien;
use crate::pose::Pose;
use crate::props::board::{Board, Side, Stuff};
use crate::rig::{Cam, Rig};
use crate::text;
use crate::util::{bump, hold, lerp, Bags, Rng, Wob};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::cell::OnceCell;

/// So high it is then (pixels at 100%), however large it is otherwise: those around it are 48, and it has a tuft.
const HIGH: f32 = 60.0;
/// About so large that is, for all that only has to know whether somebody is near.
pub const SMALL: f32 = 0.34;
fn small(c: &Ctx) -> f32 {
    (HIGH * c.area.scale / c.unit / 1.9).clamp(0.22, 0.46)
}
/// What stands under it, and how large: as under any other icon. And what becomes of that when nobody comes, or when somebody presses it,
/// and at last.
const NAMES: [&str; 5] = ["不是鸭子", "真不是", "别双击", "真不是鸭子", "好吧"];
const LETTERS: f32 = 13.0;

/// `k`: 0 it stands there as ever, 1 it is an icon, `small` as large as it is.
#[optimize(size)]
pub fn sits(p: &mut Pose, k: f32, small: f32) {
    p.size *= lerp(1.0, small, k);
    p.squash *= 1.0 - 0.07 * k;
    p.hips.y -= 0.07 * k;
    p.head.x += 0.05 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.13 * m, 0.03, 0.42) * k;
        f.pitch += 1.05 * k;
        f.yaw += 0.30 * k;
    }
    p.wing.iter_mut().for_each(|w| w.raise += 0.10 * k);
    p.life *= 1.0 - k;
    p.curious *= 1.0 - k;
    mien::SMILE.on(p, k);
}
/// Both its lids come down by `k`.
pub fn blinks(p: &mut Pose, k: f32) {
    p.face.eye.iter_mut().for_each(|e| *e = e.mix(e.shut(), k));
}

/// Its name, on a small piece of paper: that can be read on every desktop. `px`: a pixel at 100% (duck units); `pop`: it has just become
/// another one.
#[optimize(size)]
fn label(c: &mut Canvas, cam: &Cam, px: f32, a: f32, name: &str, pop: f32) {
    if a < 0.02 {
        return;
    }
    let px = px * cam.unit;
    let size = LETTERS * px;
    let wide = text::measure(name, size).x;
    let mid = cam.at(Vec3::ZERO) + Vec2::Y * (5.5 * px + 0.74 * size);
    let half = vec2(0.5 * wide + 4.5 * px, 0.74 * size) + 1.5 * px * pop;
    for (more, colour) in [(1.1 * px, ink(0xB98A5C, 0.85 * a)), (0.0, ink(0xFFF8EA, 0.96 * a))] {
        c.shape(mid, half.x + 3.0 * px, colour, |p| round_box(p, half + more, 4.5 * px + more));
    }
    text::write(c, mid - Vec2::X * 0.5 * wide, size, ink(0x5A3E2B, a), name);
}

/// Something so small is easily missed: a press beside it counts as well, this far from its middle and this high (pixels at 100%); and
/// one on its name, as with any other icon.
const PAD: [f32; 2] = [34.0, 66.0];
const NAMED: f32 = 26.0;
pub fn holds(at: Vec2, px: f32) -> bool {
    at.x.abs() < PAD[0] * px && (-NAMED * px..PAD[1] * px).contains(&at.y)
}
/// There has to be something for a press to land on: an alpha of one, which nobody sees.
pub fn pad(c: &mut Canvas, cam: &Cam, px: f32) {
    let foot = cam.at(Vec3::ZERO);
    let (w, u) = (c.w, px * cam.unit);
    let clip = |v: f32, most: usize| (v.max(0.0) as usize).min(most);
    let part = [clip(foot.x - PAD[0] * u, c.w), clip(foot.y - PAD[1] * u, c.h), clip(foot.x + PAD[0] * u, c.w), clip(foot.y + 4.0 * u, c.h)];
    let all = c.on(part);
    for y in part[1]..part[3] {
        for p in &mut all[y * w + part[0]..y * w + part[2]] {
            p[3] = p[3].max(1);
        }
    }
}

/// What the hint says, two lines each. "%" is what it is by now: that changes the more often they have played.
const HINTS: [[&str; 2]; 36] = [
    ["类型：%", "大小：很圆"],
    ["类型：%", "作者：我自己"],
    ["修改日期：刚才", "改了：呆毛"],
    ["占用空间：正好", "还剩：一点"],
    ["打开方式：捏", "关闭方式：没有"],
    ["位置：桌面", "其实：你旁边"],
    ["状态：很忙", "在忙：站着"],
    ["颜色：奶油", "手感：糯"],
    ["版本：圆的", "上个版本：也圆"],
    ["快捷键：揉", "备用：再揉"],
    ["来源：一颗蛋", "去向：不走"],
    ["只读：不行", "可以：摸"],
    ["名称：不是鸭子", "别名：也不是"],
    ["重量：保密", "体积：更保密"],
    ["出厂日期：忘了", "保质期：一直"],
    ["用途：可爱", "副作用：没有"],
    ["支持：枕头", "不支持：早起"],
    ["电量：一顿饭", "充电：再来一顿"],
    ["内存：很小", "存着：你"],
    ["权限：随便捏", "上锁：没有"],
    ["备份：影子", "放在：脚下"],
    ["语言：嘎", "外语：嘎嘎"],
    ["温度：刚好", "小心：很软"],
    ["更新：今天", "内容：没变"],
    ["密码：肚皮", "提示：按一下"],
    ["速度：慢", "原因：不急"],
    ["隐藏：成功", "被找到：不算"],
    ["里面：棉花", "外面：更软"],
    ["朋友：你", "换不换：不换"],
    ["排序：第一", "依据：我说的"],
    ["天气：晴", "因为：你在"],
    ["声音：关了", "刚才：不是我"],
    ["回收站：不去", "想去：你那边"],
    ["解压：不用", "已经：很松"],
    ["进度：快好了", "在做：坐着"],
    ["类型：%", "真名：不能说"],
];
/// What it is, and from which day on (`Past::step`).
const KINDS: [(u32, &str); 5] = [(0, "图标"), (3, "摆件"), (6, "熟客"), (11, "自己人"), (21, "你家的")];

/// The hint that comes up beside whatever has been pointed at for long enough: a card with two lines.
#[derive(Default)]
pub struct Hint {
    board: OnceCell<Board>,
    words: String,
    /// How much of it is there; and whether it is wanted.
    pop: Wob,
    on: bool,
}
impl Hint {
    /// Another one than before: all of them come once before one comes again.
    fn next(&mut self, bags: &mut Bags, rng: &mut Rng, step: u32) {
        let [a, b] = HINTS[bags.draw("hide, hint", HINTS.len(), rng)];
        let kind = KINDS.iter().rev().find(|k| step >= k.0).map_or("", |k| k.1);
        self.words = format!("{a}\n{b}").replace('%', kind);
    }
    fn first(&mut self) {
        self.words = "类型：图标\n大小：很圆".to_string();
    }
    fn step(&mut self, on: bool, dt: f32) {
        self.on = on;
        self.pop.step(on as u8 as f32, if on { 3.4 } else { 4.5 }, if on { 0.42 } else { 1.0 }, dt);
    }
    fn there(&self) -> bool {
        self.pop.x > 0.02
    }
    fn moves(&self) -> bool {
        self.there() && (self.pop.x - self.on as u8 as f32).abs() + self.pop.v.abs() * 0.1 > 0.01
    }
    /// `at`: its middle.
    fn draw(&self, rig: &mut Rig, at: Vec3, size: f32, cam: &Cam) {
        let k = self.pop.x.clamp(0.0, 1.2) * size;
        if k > 0.02 {
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(k), glam::Quat::from_rotation_x(-0.10), at - Vec3::Y * 0.24 * k);
            self.board.get_or_init(|| Board::new(vec2(1.10, 0.48), 0.0, Stuff::Paper)).draw(rig, &place, Side::Words(&self.words, 0.15), Side::Bare, cam);
        }
    }
}

/// It is an icon, and somebody looks at it: what becomes of that in every step, and how it bears it.
#[derive(Default)]
pub struct Icon {
    /// How much of it is one: 1, and 0 when it is as large as ever; and what one pixel at 100% is (duck units).
    k: f32,
    px: f32,
    /// Which day of it this is, for what the hint says; None: the very first time that is what every icon would say.
    pub step: Option<u32>,
    pub hint: Hint,
    /// Which of `NAMES` stands under it, and how new that is (1: just now).
    name: usize,
    pop: f32,
    /// Seconds since it has blinked; since the hint came up; since somebody is near.
    blink: f32,
    reads: f32,
    near: f32,
    side: f32,
    /// Seconds since it was cut short: its name and the hint do not go from one picture to the next.
    gone: f32,
}
/// It turns into one, and out of it: a crouch, a cloud, and in that it has another size.
const TURNS: f32 = 0.30;

impl Icon {
    /// `t`: seconds since it has begun to turn into one; `out`: since it began to turn back. `every`: so often it cannot help blinking.
    #[optimize(size)]
    pub fn step(&mut self, c: &mut Ctx, dt: f32, t: f32, out: Option<f32>, hand: &Hand, every: f32) {
        let into = smooth(THICK, THICK + 0.10, t);
        self.k = into * (1.0 - out.map_or(0.0, |o| smooth(THICK, THICK + 0.08, o)));
        self.px = c.area.scale / c.unit;
        let (small, right) = (small(c), c.free(1.0));
        let p = &mut *c.pose;
        p.squash -= 0.20 * bump(part(0.0, THICK + 0.06, t));
        sits(p, self.k, small);
        // Something small that has just landed there.
        p.squash += 0.14 * bump(part(THICK + 0.08, THICK + 0.30, t)) * into;
        self.blink += dt;
        if self.blink > every + 0.30 {
            self.blink = 0.0;
        }
        blinks(p, hold(self.blink - every, 0.30, 0.07, 0.09));
        // Do not breathe now.
        self.near = if hand.near(0.0, SMALL, 0.5) > 0.4 && t > TURNS { self.near + dt } else { 0.0 };
        p.cheek = [0.55 * smooth(0.2, 0.8, self.near); 2];
        // They have stopped there: up it comes, as on any other one. What does it say?
        let was = self.reads;
        self.reads = if self.near > 0.0 && hand.still > 1.0 { self.reads + dt } else { 0.0 };
        if self.reads > 0.0 && was == 0.0 {
            match self.step {
                None => self.hint.first(),
                Some(step) => self.hint.next(c.bags, c.rng, step),
            }
            self.side = if right > 1.56 { 1.0 } else { -1.0 };
        }
        // (Once it has given in there is nothing more to say about it.)
        self.hint.step(self.reads > 0.0 && out.is_none() && self.name != 4, dt);
        let look = hold(self.reads - 0.35, 1.15, 0.10, 0.10) + hold(self.reads - 3.2, 0.8, 0.10, 0.10);
        p.face.look = [p.face.look[0] * (1.0 - look) + 0.95 * self.side * look, p.face.look[1] * (1.0 - look) + 0.10 * look];
    }
    /// From here on that one of its names stands under it. (The first three come by themselves.)
    pub fn calls(&mut self, name: usize, dt: f32) {
        self.pop *= (-9.0 * dt).exp();
        if name != self.name && (name > 2 || self.name < 2) {
            (self.name, self.pop) = (name, 1.0);
        }
    }
    /// The hint has just come up.
    pub fn told(&self, dt: f32) -> bool {
        self.reads > 0.0 && self.reads <= dt
    }
    pub fn px(&self) -> f32 {
        self.px
    }
    pub fn moves(&self) -> bool {
        self.hint.moves() || self.k > 0.0 && self.k < 1.0 || self.pop > 0.05
    }
    pub fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.hint.draw(rig, vec3(0.96 * self.side, 0.52, 0.40), self.stays(), cam);
    }
    /// Its name, as far as it is an icon.
    pub fn front(&self, c: &mut Canvas, cam: &Cam) {
        label(c, cam, self.px, smooth(0.6, 1.0, self.k) * self.stays(), NAMES[self.name], self.pop);
    }
    fn stays(&self) -> f32 {
        1.0 - smooth(0.0, 0.20, self.gone)
    }
    /// Cut short. False: nothing of it is left.
    pub fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.k > 0.0 && self.stays() > 0.0
    }
}

/// What is left of it for a while: whoever leaves the pointer on it is told what this is.
#[derive(Default)]
pub struct Tip {
    hint: Hint,
    still: f32,
    was: Vec2,
    side: f32,
    /// Where it stands: it hops along with whatever the duck does.
    at: Vec2,
}
/// So long one has to stay there, and so soon it is gone again.
const RESTS: f32 = 1.0;

impl Mark for Tip {
    #[optimize(size)]
    fn step(&mut self, n: &mut Near) -> bool {
        let on = |p: Vec2| ((p - n.pose.at - vec2(0.0, 0.88)) / vec2(0.92, 1.05)).length() < 1.0;
        match n.pointer.filter(|p| on(*p) && n.hold.is_none() && n.pose.size > 0.9) {
            Some(p) if p.distance(self.was) < 0.04 => self.still += n.dt,
            Some(p) => (self.still, self.was) = (self.still.min(if self.still > RESTS { 9.0 } else { 0.0 }), p),
            None => self.still = 0.0,
        }
        // (Its belly may speak, too, and that hangs in the same place.)
        let up = self.still > RESTS && !n.says;
        if up && !self.hint.on && !self.hint.there() {
            self.hint.next(n.bags, n.rng, n.step);
            self.side = if n.free[0] > 1.78 { 1.0 } else { -1.0 };
        }
        self.at = n.pose.at;
        self.hint.step(up, n.dt);
        true
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        self.hint.draw(rig, vec3(self.at.x + 1.16 * self.side, self.at.y + 0.52, 0.95), on.min(1.0), cam);
    }
    fn pace(&self) -> f32 {
        if self.hint.moves() { crate::pace::USUAL } else { 0.0 }
    }
}

/// Nobody has asked for it: it is an icon all the same. Beside people who work, as long as they do; or by itself, until somebody comes.
pub struct Still {
    beside: Option<Beside>,
    icon: Icon,
    hand: Hand,
    cloud: Option<Cloud>,
    out: Option<f32>,
    t: f32,
}
/// So long by itself; and how often it blinks then.
const ALONE: f32 = 19.0;
const EVERY: f32 = 8.4;

impl Still {
    pub fn new(alone: bool) -> Self {
        Still { beside: (!alone).then(Beside::default), icon: Icon::default(), hand: Hand::default(), cloud: None, out: None, t: 0.0 }
    }
}
impl Act for Still {
    fn name(&self) -> &'static str {
        if self.beside.is_some() { "hide.along" } else { "hide.alone" }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        clears(c, super::DEED.low, self.t);
        self.hand.step(c, false);
        let goes = match &mut self.beside {
            // They have stopped, or it is over: it is what it was.
            Some(b) => b.step(c) && b.up() < 0.5 && b.there() > 0.9,
            None => self.t < ALONE && !(self.t > 1.0 && self.hand.near(0.0, SMALL, 0.6) > 0.5),
        };
        if !goes && self.out.is_none() {
            self.out = Some(0.0);
        }
        self.out = self.out.map(|o| o + c.dt);
        // (Before the first cloud there is nothing to turn back from.)
        for at in [Some(self.t), self.out].into_iter().flatten() {
            if at >= 0.02 && at - c.dt < 0.02 {
                self.cloud = Some(Cloud { at: vec2(0.0, 0.52), r: 0.80, t: 0.0 });
            }
        }
        if let Some(q) = &mut self.cloud {
            q.t += c.dt;
        }
        self.cloud = self.cloud.filter(|q| q.t < CLOUD);
        c.pose.curious = 0.0;
        self.icon.step(c, c.dt, self.t, self.out, &self.hand, EVERY);
        // It was nothing. It has been standing here all the time.
        if let Some(o) = self.out {
            let k = hold(o - 0.25, 1.4, 0.15, 0.3);
            face(c.pose, &mien::SMUG, -0.8, 0.5, k);
            c.pose.head.y -= 0.20 * k;
        }
        if self.out.is_some_and(|o| o > 1.7) { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.cloud = self.cloud.map(|q| Cloud { t: q.t + dt, ..q }).filter(|q| q.t < CLOUD);
        self.icon.pack(dt) || self.cloud.is_some()
    }
    fn pace(&self) -> f32 {
        if self.cloud.is_some() || self.out.is_some() || self.icon.moves() { crate::pace::USUAL } else { 12.0 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        0.10 + 1.95 * p.size + p.at.y
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.icon.front(c, cam);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if let Some(q) = &self.cloud {
            q.draw(c, cam);
        }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.icon.props(rig, cam);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They mind their manners as all that it says does (see lines.rs): nobody owns it, and nobody is told what to do.
    #[test]
    fn no_hint_is_rude() {
        for t in HINTS.iter().flatten().chain(&NAMES) {
            assert!(!["主人", "胖", "瘦", "丑", "死", "病", "黄", "必须", "应该", "加油", "怪你", "求你"].iter().any(|w| t.contains(w)), "{t}");
        }
    }
    /// Thirty of them at least, all different, none too long for its card, and we have every letter.
    #[test]
    fn every_hint_fits_its_card() {
        assert!(HINTS.len() >= 30);
        let mut all: Vec<_> = HINTS.iter().map(|h| h.join("\n")).collect();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), HINTS.len());
        for (line, kind) in HINTS.iter().flatten().flat_map(|l| KINDS.map(|k| (l, k.1))) {
            let line = line.replace('%', kind);
            assert!(line.chars().count() <= 7 && line.matches('：').count() == 1, "{line}");
            assert!(line.chars().all(text::has), "{line}: a letter is missing");
        }
        assert!(NAMES.iter().flat_map(|n| n.chars()).all(text::has));
    }
    /// All of them come once before one comes again.
    #[test]
    fn no_hint_comes_again_before_all_have_come() {
        let (mut hint, mut bags, mut rng) = (Hint::default(), Bags::default(), Rng::new(3));
        let mut all = std::collections::BTreeSet::new();
        for i in 0..HINTS.len() {
            hint.next(&mut bags, &mut rng, 1);
            assert!(all.insert(hint.words.clone()), "{} comes again after {i}", hint.words);
        }
    }
}
