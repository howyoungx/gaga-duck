//! How many pictures a second are worth drawing. That is decided here and nowhere else:
//!
//!   60   A hand is on it. And while people are at it (they have just let go, or it follows their pointer with its eyes), as
//!        long as something moves that quickly. Whatever an act calls quick is so as well: a game, a shake of the head.
//!   30   What it does by itself, a blink, hearts that rise. Fewer, down to 12, while that hardly moves.
//!   12   It only stands there and breathes. Fewer, down to 6, as long as nobody could tell the pictures apart.
//!    8   It sleeps. (Unless its act has more to show: it kicks its quilt off.)
//!    0   It is hidden.
//!
//! When nobody has touched the computer for a while, every picture stays for one turn of the screen longer than that: 30
//! instead of 60, 20 instead of 30, 10 instead of 12, 7 instead of 8. Unless they have asked for what it does.
//!
//! A shell may take fewer to save power, never more. Who asks for what is told by `studio rest`.

pub const QUICK: f32 = 60.0;
pub const USUAL: f32 = 30.0;
pub const BREATH: f32 = 12.0;
pub const ASLEEP: f32 = 8.0;
/// Of something that only breathes, the next picture is due when it has moved by so many pixels; and after a sixth of a
/// second anyhow, because something may set off at any moment.
const STEP: f32 = 0.4;
const LEAST: f32 = 6.0;
/// Nobody has touched the computer at all for so many seconds: they read, watch something, or have left.
pub const WHILE: f32 = 20.0;

/// Who asks, and for how many pictures a second.
pub type Ask = (&'static str, f32);

/// What there is to know about a moment.
#[derive(Clone, Copy, Debug)]
pub struct Moment<'a> {
    pub hidden: bool,
    /// Fingers hold it, press on one of its things, rub it, or give it another size.
    pub hand: bool,
    /// People are at it: they have only just let go, or it follows their pointer with its eyes.
    pub company: bool,
    /// Nobody has touched the computer for a while, nor have they asked for what it does.
    pub left: bool,
    pub asleep: bool,
    /// What it is doing (see `Act::pace`).
    pub act: Ask,
    /// How fast it moved from the last picture but one to the last (pixels a second on a screen of the usual fineness).
    /// None: nobody knows, for other things are there than before.
    pub speed: Option<f32>,
    /// That is all there is: nothing flat is to be seen beside it.
    pub alone: bool,
    /// What moves besides: flesh, lids, hearts.
    pub others: &'a [Ask],
    /// Words that pop up are as quick as an act that says so.
    pub words: Ask,
}

/// Pictures a second, and who wants the most of them.
pub fn wants(m: &Moment) -> Ask {
    if m.hidden {
        return ("hidden", 0.0);
    }
    if m.hand {
        return ("hand", QUICK);
    }
    let (who, n) = by_itself(m);
    (who, if m.left { 60.0 / (60.0 / n.max(0.1) + 1.0) } else { n })
}

fn by_itself(m: &Moment) -> Ask {
    let (name, own) = m.act;
    if m.asleep && own <= BREATH {
        return (name, own.min(ASLEEP));
    }
    let most = if m.company { QUICK } else { USUAL };
    let moves = m.speed.map_or(0.0, of).min(most);
    let own = match m.speed {
        Some(v) if m.alone && own <= BREATH => (v / STEP).clamp(own.min(LEAST), own),
        Some(_) if m.alone && own <= USUAL => own.min(moves.max(BREATH)),
        _ => own,
    };
    let others = m.others.iter().map(|o| (o.0, o.1.min(most)));
    [("moves", moves), m.words].into_iter().chain(others).fold((name, own), |a, b| if b.1 > a.1 { b } else { a })
}

/// For something that goes `speed` pixels a second. The screen turns 60 times a second, and a picture may stay for several
/// turns: as long as an edge that moves gets hardly more than a pixel ahead of it, nobody sees that.
pub fn of(speed: f32) -> f32 {
    60.0 / (1.0 + (72.0 / speed.max(1e-3)).floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALM: Moment = Moment { hidden: false, hand: false, company: false, left: false, asleep: false, act: ("idle", 12.0), speed: Some(0.0), alone: true, others: &[], words: ("bubble", 0.0) };
    /// All that can be going on at the same time, as quick as can be.
    const WILD: Moment = Moment { company: true, act: ("rope", 60.0), speed: Some(900.0), alone: false, others: &[("flesh", 60.0), ("lids", 30.0)], words: ("bubble", 60.0), ..CALM };

    #[test]
    fn hidden_it_is_not_drawn_at_all() {
        for m in [CALM, WILD] {
            assert_eq!(wants(&Moment { hidden: true, hand: true, ..m }).1, 0.0);
        }
    }

    #[test]
    fn a_hand_on_it_gets_all_there_is() {
        for asleep in [false, true] {
            for m in [CALM, WILD] {
                // A finger that keeps still does not tell the computer that it is still there.
                for left in [false, true] {
                    assert_eq!(wants(&Moment { hand: true, asleep, left, ..m }).1, 60.0);
                }
            }
        }
    }

    #[test]
    fn asleep_eight_are_enough_whatever_trembles() {
        let m = Moment { asleep: true, act: ("sleep", 10.0), ..WILD };
        assert_eq!(wants(&m).1, 8.0);
        assert_eq!(wants(&Moment { act: ("away", 4.0), ..m }).1, 4.0);
        // It kicks its quilt off: that is worth seeing.
        assert!(wants(&Moment { act: ("sleep", 30.0), others: &[], words: CALM.words, company: false, ..m }).1 == 30.0);
    }

    #[test]
    fn it_only_breathes() {
        let at = |v: f32| wants(&Moment { speed: Some(v), ..CALM }).1;
        assert_eq!((at(0.0), at(2.0), at(3.2), at(4.8)), (6.0, 6.0, 8.0, 12.0));
        // Whoever wants fewer still gets fewer.
        assert_eq!(wants(&Moment { act: ("away", 4.0), ..CALM }).1, 4.0);
        // With something flat beside it nobody knows how much of that moves: then what the act says counts.
        assert_eq!(wants(&Moment { alone: false, ..CALM }).1, 12.0);
        assert_eq!(wants(&Moment { speed: None, ..CALM }).1, 12.0);
    }

    #[test]
    fn what_it_does_by_itself_gets_thirty_and_sixty_only_with_company() {
        let quick = Moment { act: ("nod", 30.0), speed: Some(400.0), others: &[("flesh", 60.0)], ..CALM };
        assert_eq!(wants(&quick).1, 30.0);
        assert_eq!(wants(&Moment { company: true, ..quick }).1, 60.0);
        // It holds still for a moment.
        assert_eq!(wants(&Moment { speed: Some(1.0), others: &[], ..quick }).1, 12.0);
        assert_eq!(wants(&Moment { others: &[("lids", 30.0)], ..CALM }), ("lids", 30.0));
        // An act that says it is quick is taken at its word, and so are words.
        assert_eq!(wants(&Moment { act: ("shake", 60.0), ..CALM }).1, 60.0);
        assert_eq!(wants(&Moment { words: ("bubble", 60.0), ..CALM }).1, 60.0);
    }

    #[test]
    fn nobody_is_there() {
        let left = |act| wants(&Moment { left: true, act, alone: false, ..CALM }).1.round();
        assert_eq!([60.0, 30.0, 20.0, 12.0].map(|n| left(("act", n))), [30.0, 20.0, 15.0, 10.0]);
        assert_eq!(wants(&Moment { left: true, asleep: true, act: ("sleep", 10.0), ..CALM }).1.round(), 7.0);
        assert_eq!(wants(&Moment { left: true, hidden: true, ..WILD }).1, 0.0);
    }

    #[test]
    fn faster_is_never_fewer() {
        let mut last = 0.0;
        for v in 0..400 {
            let n = of(v as f32);
            // A picture stays for so many turns of the screen, and never for half a one.
            let turns = 60.0 / n;
            assert!(n >= last && (turns - turns.round()).abs() < 1e-3, "{v}: {n}");
            last = n;
        }
        assert_eq!(last, 60.0);
    }
}
