//! How people find out what to do, if possible without a word: the thing makes half a move by itself, three times. Then the duck says
//! in a few words what it would like. And if still nobody comes it does it alone, lazily. Whoever knows how it goes is shown it only
//! once; and whoever leaves in the middle has kept it company all the same, it comes to its end by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Nudge {
    /// Now the thing makes half a move.
    Shows,
    /// Now it says what to do: no more than eight letters.
    Says,
    /// From now on it does it by itself (`Wait::alone`).
    Alone,
}

const EVERY: f32 = 3.0;
const SHOWS: u32 = 3;
/// So long it waits for people who know how it goes.
const LEFT: f32 = 8.0;

#[derive(Default)]
pub struct Wait {
    t: f32,
    n: u32,
    knows: bool,
    alone: bool,
}

impl Wait {
    /// `knows`: they have done this before.
    pub fn new(knows: bool) -> Self {
        Wait { knows, ..Wait::default() }
    }
    /// In every step in which their hand is wanted. `hand`: they are at it. What is to be done about it comes once, when it is time.
    pub fn step(&mut self, dt: f32, hand: bool) -> Option<Nudge> {
        if hand {
            *self = Wait::new(true);
            return None;
        }
        self.t += dt;
        let shows = if self.knows { 1 } else { SHOWS };
        let due = |n: u32| match n {
            _ if n < shows => (EVERY * (n + 1) as f32, Nudge::Shows),
            _ if self.knows => (LEFT, Nudge::Alone),
            _ if n == shows => (EVERY * (n + 1) as f32, Nudge::Says),
            _ => (EVERY * (n + 1) as f32, Nudge::Alone),
        };
        let (at, what) = due(self.n);
        if self.alone || self.t < at {
            return None;
        }
        self.n += 1;
        self.alone = what == Nudge::Alone;
        Some(what)
    }
    /// Nobody has come, or they have gone: it does it by itself, until somebody puts a hand to it.
    pub fn alone(&self) -> bool {
        self.alone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waits(w: &mut Wait, secs: f32) -> Vec<(f32, Nudge)> {
        (1..=(secs * 60.0) as usize).filter_map(|i| Some((i as f32 / 60.0, w.step(1.0 / 60.0, false)?))).collect()
    }

    #[test]
    fn it_shows_it_says_it_does_it_alone() {
        use Nudge::*;
        let mut w = Wait::new(false);
        let all = waits(&mut w, 60.0);
        assert_eq!(all.iter().map(|n| n.1).collect::<Vec<_>>(), [Shows, Shows, Shows, Says, Alone]);
        assert!(all.iter().enumerate().all(|(i, n)| (n.0 - 3.0 * (i + 1) as f32).abs() < 0.05), "{all:?}");
        assert!(w.alone());
        // Somebody comes, does it, and goes: they are shown it once more, and that is enough.
        assert_eq!(w.step(0.02, true), None);
        assert!(!w.alone());
        let all = waits(&mut w, 60.0);
        assert_eq!(all.iter().map(|n| n.1).collect::<Vec<_>>(), [Shows, Alone]);
        assert!((all[1].0 - 8.0).abs() < 0.05 && w.alone());
    }
}
