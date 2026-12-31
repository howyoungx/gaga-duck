//! A stage for looking at the props by themselves: `studio act show with=food`. Not part of the pet's life.
use super::{Act, Ctx, Flow, Room};
use crate::props;
use crate::rig::{Cam, Rig};

pub struct Show {
    what: Box<dyn Fn(&mut Rig, &Cam, f32)>,
    t: f32,
}

impl Show {
    /// `what`: the prop's file, and what else its `show` understands: "food", "chick:red".
    pub fn new(what: &str) -> Option<Self> {
        let (file, with) = what.split_once(':').unwrap_or((what, ""));
        let what = match file {
            "food" => props::food::show(with),
            "chick" => props::chick::show(with),
            "rope" => props::rope::show(with),
            "bed" => props::bed::show(with),
            "egg" => props::egg::show(with),
            "bundle" => props::bundle::show(with),
            "calendar" => props::calendar::show(with),
            "souvenir" => props::souvenir::show(with),
            "toys" => props::toys::show(with),
            "sign" => props::sign::show(with),
            "tub" => props::tub::show(with),
            "crate" => props::crate_box::show(with),
            "board" => props::board::show(with),
            "later" => props::later::display(with),
            "foam" => props::foam::show(with),
            "gifts" => props::gifts::show(with),
            "plate" => Box::new(props::plate::show_all),
            _ => return None,
        };
        Some(Show { what, t: 0.0 })
    }
}

impl Act for Show {
    fn name(&self) -> &'static str {
        "show"
    }
    fn busy(&self) -> bool {
        true
    }
    fn shows_duck(&self) -> bool {
        false
    }
    fn room(&self) -> Room {
        Room { left: 3.0, right: 3.0, up: 3.5, down: 1.0 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        Flow::Stay
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        (self.what)(rig, cam, self.t);
    }
}
