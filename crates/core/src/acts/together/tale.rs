//! On another day, when they meet, it comes back once to what they have done together: to what went wrong with it, not to what the two of
//! them have achieved, and never to what people did or did not do. A companion that remembers is worth coming back to.
use super::DEEDS;
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow};
use crate::mien;
use crate::mood::today;
use crate::pet::{Ask, Pet};
use crate::util::{hold, smooth};

/// After so many days it does not speak of it any more.
const OLD: u32 = 7;

/// They have met, and it has nothing else to do. None: there is nothing to tell, or not yet.
pub fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (deed, day) = p.memory.tale?;
    let since = today(p.now).wrapping_sub(day);
    if since == 0 {
        return None;
    }
    p.memory.tale = None;
    p.ask(Ask::Save);
    (deed < DEEDS.len() && since <= OLD).then(|| of(deed))
}
/// How it comes back to that one.
pub fn of(deed: usize) -> Box<dyn Act> {
    DEEDS[deed].next.map_or_else(|| Box::new(Tale { deed }) as Box<dyn Act>, |next| next())
}

/// Says its line about that deed for the next day: "NAME.next".
pub fn tell(c: &mut Ctx, deed: &str) {
    if let Some(k) = super::find(deed) {
        super::says(c, k, "next", 0);
    }
}

/// What it does with that if the deed has nothing better: it says it, a little too casually.
struct Tale {
    deed: usize,
}

impl Act for Tale {
    fn name(&self) -> &'static str {
        "tale"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        if c.at(0.35) {
            super::says(c, self.deed, "next", 0);
        }
        let k = hold(t, 3.4, 0.25, 0.4);
        mien::SMUG.on(c.pose, k);
        c.pose.head.y += 0.18 * k * (1.0 - smooth(1.6, 2.0, t));
        c.pose.squash += 0.025 * k;
        c.pose.tail.x += 0.5 * osc(t, 3.0) * hold(t - 1.9, 0.9, 0.1, 0.3);
        if t > 3.4 { Flow::Done } else { Flow::Stay }
    }
}
