//! Once it is grown the days go on: what still comes then, years later, too. When what has been is in
//! `Grow::late`: the year it last tried its shell on, the day it last looked at a pea, the day its egg came.
use super::Says;
use crate::acts::Act;
use crate::pet::Pet;

/// Sheet 83 is done: all that comes by itself, and the time machine goes a year ahead.
pub const READY: bool = false;

/// Things 16 to 23, as the menu calls them. (For now. The last six it makes itself: one for each of `super::NATURES`.)
pub const NAMES: [&str; 8] = ["纸板的你", "毛团", "没字的书", "牙签杠铃", "倒着的奖杯", "玉米雕像", "半根弹簧", "面团脸"];
const DAYS: f64 = 366.0;

/// It stands about, and somebody is there (`grow::due`).
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
/// In every step, before its corner is looked after.
pub(crate) fn tend(_p: &mut Pet, _dt: f32) {}
/// The time machine: a year from now. What it has and what stands in its corner is not real there: `Pet::present` gives it back what it had.
pub(crate) fn ahead(p: &mut Pet) {
    // (What they have bought at another hour before that, they have bought.)
    let real = p.real();
    if let Some(b) = &mut p.before {
        b.memory = real;
    }
    p.desk.ahead = true;
    p.jump(DAYS * 86_400.0, false);
}

pub const SAYS: Says = &[];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Now;

    /// What is to be seen there in a year is not real; what they have bought at another hour before that is.
    #[test]
    fn a_year_ahead_gives_nothing_away() {
        let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(1, now);
        p.load("gaga 1\nborn 1790000000\ngrow 1\ngrow.id 5\nown 0\nown 5\nset 5\nnest 0\npea.made 80\n");
        p.begin();
        p.jump(3600.0, false);
        p.memory.grow.gain(3);
        p.memory.grow.spent = 40;
        ahead(&mut p);
        let g = &mut p.memory.grow;
        (g.set, g.out, g.days) = (vec![16, 17], true, 300);
        [16, 17].into_iter().for_each(|k| g.gain(k));
        let mut q = Pet::new(2, now);
        q.load(&p.save());
        p.present();
        for g in [&p.memory.grow, &q.memory.grow] {
            assert_eq!((&g.own[..], &g.set[..], g.out, g.spent), (&[0, 5, 3][..], &[5][..], false, 40));
        }
        assert!(!p.desk.ahead && p.now.unix == now.unix);
    }
}
