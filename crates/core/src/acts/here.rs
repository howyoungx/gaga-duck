//! People start the program once more, and the duck is there already: it waves to them where it stands, and says so. And
//! what else the program around it wants people to hear from it.
use super::keys::{grin, osc};
use super::{Act, Ctx, Flow};
use crate::lines::Say;
use crate::look;
use crate::mood::Band;
use crate::pet::Pet;
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, hold, part};
use std::f32::consts::FRAC_PI_2;

/// It hops for so long, and is done after so long.
const HOP: f32 = 0.36;
const LONG: f32 = 2.5;

#[derive(Default)]
pub struct Here;

impl Act for Here {
    fn name(&self) -> &'static str {
        "here"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        // Towards the pointer: there people are looking just now.
        let s = if c.hand.pointer.is_some_and(|p| p.x < c.spot.x) { -1.0 } else { 1.0 };
        if c.at(0.10) {
            c.sound(Sound::Quack, 1.05, 0.35);
        }
        if c.at(HOP) {
            c.soft.bounce(-1.8);
        }
        let p = &mut *c.pose;
        p.at.y = 0.14 * bump(part(0.06, HOP, t));
        p.beak = 0.45 * bump(part(0.10, 0.50, t));
        let waves = hold(t - 0.16, LONG - 0.3, 0.20, 0.35);
        // Up and down around level: higher up a wing so short vanishes beside the head.
        let hangs = look::NODES[Node::WingL as usize].0 - look::SHOULDER;
        let level = FRAC_PI_2 - hangs.x.atan2(-hangs.y);
        p.wing[(s < 0.0) as usize].raise += waves * (level + 0.06 + 0.46 * osc(t - 0.28, 2.7));
        p.lean.z += 0.05 * s * waves;
        p.head.z += s * (0.13 + 0.03 * osc(t - 0.34, 2.7)) * waves;
        p.head.y += 0.22 * s * waves;
        p.face.look = [0.5 * s * waves, 0.0];
        p.face.smile += 0.6 * waves;
        p.face.blush += 0.25 * waves;
        grin(p, hold(t - 0.7, LONG - 1.2, 0.08, 0.10));
        if t < LONG { Flow::Stay } else { Flow::Done }
    }
}

impl Pet {
    /// Somebody looks for it. False: there is nothing of it to be seen that could answer.
    pub fn here(&mut self) -> bool {
        if self.hidden || self.gone().is_some() || self.doing() == "egg" {
            return false;
        }
        self.alone = 0.0;
        if self.asleep() {
            self.say(Say::SleepTalk);
        } else if self.mood.band() == Band::Gloom {
            self.say(Say::Gloom);
        } else if !self.busy() {
            // (Whom it plays with, or who has it in his hand, has found it.)
            self.say(Say::Here);
            self.play(Box::new(Here), 0.15);
        }
        true
    }

    /// Something people should know. False: this is no moment for it, it is worth asking again.
    pub fn mention(&mut self, s: Say) -> bool {
        let w = &self.world;
        let there = !w.typing && !w.hush && w.quiet < 60.0;
        let free = self.settings.talk && !self.hidden && self.gone().is_none() && self.doing() != "egg" && !self.asleep() && !self.busy();
        let now = there && free && self.words().is_none();
        if now {
            self.say(s);
        }
        now
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Wish;
    use crate::lines::lines;
    use crate::pet::Area;
    use crate::util::Now;

    /// Lets so many seconds pass.
    fn live(p: &mut Pet, secs: f32) {
        for _ in 0..(secs * 30.0) as usize {
            let now = p.now.later(1.0 / 30.0);
            p.tick(1.0 / 30.0, now);
        }
    }
    fn duck(hour: u8) -> Pet {
        let mut p = Pet::new(3, Now { unix: 1_798_300_000.0, hour, minute: 0, month: 12, day: 26, weekday: 6 });
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
        p.memory.born = 1_797_000_000.0;
        p.begin();
        live(&mut p, 5.0);
        p
    }
    fn says(p: &Pet, s: Say) -> bool {
        lines(s).iter().any(|l| Some(l.0) == p.words())
    }

    #[test]
    fn it_waves_where_it_stands() {
        let mut p = duck(15);
        let spot = p.spot;
        assert!(p.here());
        live(&mut p, 0.8);
        assert!(p.doing() == "here" && says(&p, Say::Here), "{} {:?}", p.doing(), p.words());
        assert!(p.pose().wing.iter().any(|w| w.raise > 0.8), "{:?}", p.pose().wing);
        live(&mut p, 2.5);
        assert!(p.doing() != "here" && p.spot == spot);
    }

    #[test]
    fn asleep_it_mumbles_and_sleeps_on() {
        let mut p = duck(3);
        assert!(p.asleep() && p.here() && says(&p, Say::SleepTalk), "{} {:?}", p.doing(), p.words());
        live(&mut p, 1.0);
        assert!(p.asleep());
    }

    #[test]
    fn it_mentions_things_when_people_can_listen() {
        let mut p = duck(15);
        p.say(Say::Hello);
        assert!(!p.mention(Say::DiskFull) && says(&p, Say::Hello));
        live(&mut p, 12.0);
        p.world.typing = true;
        assert!(!p.mention(Say::DiskFull));
        p.world.typing = false;
        p.settings.talk = false;
        assert!(!p.mention(Say::DiskFull));
        p.settings.talk = true;
        assert!(p.mention(Say::DiskFull) && says(&p, Say::DiskFull), "{:?}", p.words());
        // In its egg nobody would know who that was.
        let mut p = Pet::new(3, p.now);
        p.begin();
        assert!(p.doing() == "egg" && !p.mention(Say::Unreadable));
        assert!(!duck(3).mention(Say::Unreadable));
    }

    #[test]
    fn who_cannot_be_seen_does_not_answer() {
        let mut p = duck(15);
        p.hidden = true;
        assert!(!p.here());
        p.hidden = false;
        // At play with somebody: they have found it, and it goes on.
        p.wish(Wish::Eat(0));
        live(&mut p, 0.5);
        assert!(p.here() && p.doing() == "feed");
    }
}
