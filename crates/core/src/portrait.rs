//! A picture of it to keep and to send: only the duck and what it holds, everything around it transparent.
use crate::acts::sign;
use crate::canvas::Canvas;
use crate::lines::Say;
use crate::mood::Band;
use crate::pet::Pet;
use crate::raster::Raster;
use crate::rig::Cam;
use crate::soft::Soft;

/// Pixels per duck unit: it gets about 480 pixels high.
const FINE: f32 = 216.0;
/// Empty pixels around it.
const RIM: usize = 12;
/// The picture grows by so much at a time where something goes up to its edge, and has grown by so much at most (duck units).
const MORE: f32 = 0.6;
const MOST: f32 = 3.0;

/// Where the picture has gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copied {
    Clipboard,
    /// A file, because the clipboard would not take it.
    File,
    Nowhere,
}

impl Pet {
    /// What it looks like now, with all that it has around it: seen from where people see it, and nothing of that is cut off.
    /// With a sign in its wings it stands still and shows it; and it never blinks.
    pub fn portrait(&mut self, scale: f32) -> Canvas {
        let unit = FINE * scale;
        let sign = self.sign.as_ref().filter(|s| s.stays() && self.act.shows_duck()).map(|s| s.text());
        let mut pose = self.pose;
        pose.face.eye = self.awake;
        let still = Soft::default();
        let reach = self.rig.reach;
        let show = sign.map(|text| {
            pose = sign::posed(text);
            let mut held = sign::Held::new(text);
            held.hold(&mut pose, "sign", &mut self.rig, &still, Default::default(), 0.0);
            held
        });
        let (first, flat) = (self.act.room(), self.act.furnished());
        let mut r = first;
        let c = loop {
            let (w, h) = (((r.left + r.right) * unit).ceil() as usize, ((r.up + r.down) * unit).ceil() as usize);
            let cam = Cam::new(r.left * unit, r.up * unit, unit, self.act.tilt());
            self.rig.bend(&pose, &still, &cam);
            self.rig.pin(&pose, &still);
            self.act.props(&mut self.rig, &cam);
            if let Some(s) = &show {
                s.draw(&mut self.rig, &cam);
            }
            let mut c = Canvas::new(w, h);
            if flat {
                self.act.behind(&mut c, &cam);
            }
            self.rig.draw(&mut Raster::new(w, h), &mut c.px, &pose, self.act.shows_duck(), unit);
            if flat {
                self.act.front(&mut c, &cam);
            }
            if self.act.glazed() {
                self.act.air(&mut c, &cam);
            }
            // A chick, say, that stands half out of it.
            let on = |x: usize, y: usize| c.px[y * w + x][3] > 0;
            let (row, col) = (|y: usize| (0..w).any(|x| on(x, y)), |x: usize| (0..h).any(|y| on(x, y)));
            let mut grown = false;
            for (side, was, out) in [(&mut r.left, first.left, col(0)), (&mut r.right, first.right, col(w - 1)), (&mut r.up, first.up, row(0)), (&mut r.down, first.down, row(h - 1))] {
                if out && *side < was + MOST {
                    *side += MORE;
                    grown = true;
                }
            }
            if !grown {
                break c;
            }
        };
        // Fingers feel for the duck on the screen, not for the one in the picture.
        self.rig.reach = reach;
        self.redraw();
        self.frame();
        // (Nobody has seen that one.)
        self.shown = None;
        crop(&c)
    }

    /// How it went with the picture: it holds still for a flash and says a word about it. When it is in the middle of something it
    /// only says it; and so it does on its egg and under its cloud, for it does not get up there (see `brain::urge`).
    pub fn copied(&mut self, to: Copied) {
        let say = match to {
            Copied::Clipboard => Say::Copied,
            Copied::File => Say::Saved,
            Copied::Nowhere => Say::NotCopied,
        };
        let sits = self.mood.band() == Band::Gloom || self.brooding().is_some() && !self.holds();
        if sits || self.busy() || self.asleep() || self.hidden || self.gone().is_some() || to == Copied::Nowhere {
            self.answer(say);
        } else {
            self.play(Box::new(sign::Snap::new(say)), 0.08);
        }
    }
}

/// Cuts off what is empty, but for a narrow rim.
fn crop(c: &Canvas) -> Canvas {
    let on = |x: usize, y: usize| c.px[y * c.w + x][3] > 0;
    let rows = || (0..c.h).filter(|&y| (0..c.w).any(|x| on(x, y)));
    let cols = || (0..c.w).filter(|&x| (0..c.h).any(|y| on(x, y)));
    let (Some(x0), Some(x1), Some(y0), Some(y1)) = (cols().next(), cols().next_back(), rows().next(), rows().next_back()) else { return Canvas::new(1, 1) };
    let mut o = Canvas::new(x1 - x0 + 1 + 2 * RIM, y1 - y0 + 1 + 2 * RIM);
    o.lay(c, RIM as i32 - x0 as i32, RIM as i32 - y0 as i32, 1.0);
    o
}
