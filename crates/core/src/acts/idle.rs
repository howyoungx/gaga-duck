//! Standing about. Breathing, blinking and looking around come by themselves (life.rs).
use super::{Act, Ctx, Flow};

pub struct Idle {
    /// Seconds until the brain is asked for something new.
    len: f32,
}

impl Idle {
    pub fn new(len: f32) -> Self {
        Idle { len }
    }
}

impl Default for Idle {
    fn default() -> Self {
        Idle::new(30.0)
    }
}

impl Act for Idle {
    fn name(&self) -> &'static str {
        "idle"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if c.t > self.len { Flow::Done } else { Flow::Stay }
    }
    fn pace(&self) -> f32 {
        12.0
    }
}
