//! Wide scenes, games above all: cells of any shape, a camera that can stay with the duck, a pointer that only moves.
//!
//!   studio game NAME [with=X] [from=0] [secs=8] [every=0.25] [cols=3] [box=L,R,D,U] [follow] [zoom=1] [size=1]
//!               [seed=7] [mood=70] [fed] [best=0] [record] [jumps=0] [means=desk] [screen=W,H] [spot=X,Y] [bg=e2e8ee] [quiet]
//!               [move=T:X,Y>T:X,Y...]... [hand] [tap=T:X,Y]... [robot=FROM,TO] [menu=T] [shut=T] [cut=T:NAME] [out=shots/game-NAME.png]
//!               [frames=DIR]    (bg: a colour, page, code, photo, or a picture; see Wall)
//!
//! Times count from the start of the act; places are duck units from where the duck stood then, y up; `box` is the
//! piece of the desktop that is shown (with `follow`: from the duck). `move` hands go nowhere else and press nothing;
//! `hand` marks where they are. `catch with=itself` plays by itself. `fed`: right after a meal. `record`: it has broken
//! one today. `menu`, `shut`: its menu is opened, and closed again. `cut`: from then on something else is wanted of it.
//! `jumps`: so often it has skipped with people before; `means`: page, touch or keys, whatever they play with; `letters`: the scale
//! of the smallest letters there (`Pet::letters`, 0.85 on a page). `robot`: between
//! those two moments somebody skips who listens to the chicks, and is good at it: one tap on the duck to begin with, and one for
//! every peep.
use super::{Sheet, Wall};
use gaga_core::acts::by_name;
use gaga_core::glam::Vec2;
use gaga_core::mood::Care;
use gaga_core::pet::{Area, Means, Pet, Pointer};
use gaga_core::synth::Sound;
use gaga_core::util::{lerp, Now};

pub fn run(args: &[String]) {
    let name = args.first().cloned().unwrap_or_default();
    let get = |k: &str, d: &str| args.iter().find_map(|a| a.strip_prefix(&format!("{k}="))).unwrap_or(d).to_string();
    let num = |k: &str, d: f32| get(k, &d.to_string()).parse::<f32>().unwrap_or(d);
    let has = |k: &str| args.iter().any(|a| a == k);
    let nums = |k: &str, d: &str| get(k, d).split(',').filter_map(|v| v.parse::<f32>().ok()).collect::<Vec<_>>();
    let point = |s: &str| {
        let (t, xy) = s.split_once(':').expect("T:X,Y");
        let (x, y) = xy.split_once(',').expect("T:X,Y");
        (t.parse::<f32>().unwrap(), Vec2::new(x.parse().unwrap(), y.parse().unwrap()))
    };
    let all = |k: &str| args.iter().filter_map(|a| a.strip_prefix(&format!("{k}="))).map(str::to_string).collect::<Vec<_>>();
    let ways: Vec<Vec<(f32, Vec2)>> = all("move").iter().map(|s| s.split('>').map(point).collect()).collect();
    let mut taps: Vec<(f32, Vec2)> = all("tap").iter().map(|s| point(s)).collect();
    taps.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (mut menu, mut shut) = (num("menu", -1.0), num("shut", -1.0));
    let mut cut = get("cut", "").split_once(':').and_then(|(t, n)| Some((t.parse::<f32>().ok()?, by_name(n, "")?)));

    let now = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
    let screen = nums("screen", "1600,900");
    let zoom = num("zoom", 1.0);
    let mut pet = Pet::new(num("seed", 7.0) as u64, now);
    pet.areas = vec![Area { x: 0.0, y: 0.0, w: screen[0] * zoom, h: screen[1] * zoom, scale: zoom }];
    let spot = nums("spot", "800,600");
    pet.spot = Vec2::new(spot[0], spot[1]) * zoom;
    pet.memory.born = 1.7e9;
    pet.memory.catch_best = num("best", 0.0) as u32;
    pet.memory.rope_best = pet.memory.catch_best;
    pet.memory.jumps = num("jumps", 0.0) as u32;
    pet.means = match &*get("means", "desk") {
        "page" => Means::Page,
        "touch" => Means::Touch,
        "keys" => Means::Keys,
        _ => Means::Desk,
    };
    pet.letters = num("letters", 0.0);
    pet.memory.record = if has("record") { now.date() } else { 0 };
    pet.settings.size = num("size", 1.0) as u8;
    pet.come_home();
    pet.home = pet.spot;
    pet.mood.set(num("mood", 70.0));
    if has("fed") {
        pet.mood.care(Care::Food(false), now);
    }
    let mut t = -0.5f32;
    let mut clock = 0.0f64;
    let robot = nums("robot", "");
    let mut due: Vec<f32> = robot.first().copied().into_iter().collect();
    let mut tick = |pet: &mut Pet, t: f32, quiet: bool| {
        clock += 1.0 / 60.0;
        if due.iter().any(|d| *d <= t) {
            due.retain(|d| *d > t);
            let at = pet.spot + Vec2::new(0.1, -0.6) * pet.unit();
            pet.pointer(Pointer::Down(at));
            pet.pointer(Pointer::Up(at));
        }
        pet.tick(1.0 / 60.0, Now { unix: now.unix + clock, ..now });
        for c in pet.cues() {
            // (The peep to jump to has a loudness of its own; see core/tests/rope.rs.)
            let now = match c.sound {
                Sound::Peep if [0.72, 0.36].iter().any(|g| (c.gain - g).abs() < 1e-3) => Some(0.0),
                Sound::Ga if (c.pitch - 1.75).abs() < 1e-3 => Some(0.0),
                Sound::Sneeze => Some(0.43 / c.pitch),
                _ => None,
            };
            if let (Some(on), &[from, to]) = (now, &robot[..]) {
                let at = t + c.delay + on + 0.02;
                if at > from + 0.3 && at < to {
                    due.push(at);
                }
            }
            if !quiet {
                println!("  {t:6.2}s {:?} pitch {:.2} gain {:.2} pan {:+.2} delay {:.2}", c.sound, c.pitch, c.gain, c.pan, c.delay);
            }
        }
        for a in pet.asks() {
            println!("  {t:6.2}s asks {a:?}");
        }
    };
    while t < 0.0 {
        tick(&mut pet, t, true);
        t += 1.0 / 60.0;
    }
    let Some(act) = by_name(&name, &get("with", "")) else {
        return println!("no act called {name:?}");
    };
    pet.play(act, 0.3);
    let (home, unit) = (pet.spot, pet.unit());
    let desk = |v: Vec2| home + Vec2::new(v.x, -v.y) * unit;

    let (from, secs, every, cols) = (num("from", 0.0), num("secs", 8.0), num("every", 0.25), num("cols", 3.0) as usize);
    let b = nums("box", if has("follow") { "-1.6,1.6,-0.5,2.9" } else { "-4.6,4.6,-0.9,4.4" });
    let (cw, ch) = (((b[1] - b[0]) * unit) as i32, ((b[3] - b[2]) * unit) as i32);
    let wall = Wall::new(&get("bg", "e2e8ee"));
    let bg = wall.px[0];
    let cells = (secs / every).round().max(1.0) as usize;
    let mut sheet = Sheet::new((cw as usize + 4) * cols, (ch as usize + 4) * cells.div_ceil(cols), bg);
    let frames = get("frames", "");
    let quiet = has("quiet");
    let (mut i, mut was, mut n, mut hand) = (0, pet.doing(), 0, None);
    let mut slow = (0.0f64, 0.0f64, 0u32);
    let (mut large, mut last, mut all) = ((0, 0), (0, 0), [0; 4]);
    t = 0.0;
    while t < from + secs {
        for w in &ways {
            if let Some(k) = w.windows(2).position(|p| t >= p[0].0 && t < p[1].0) {
                let (a, b) = (w[k], w[k + 1]);
                let s = (t - a.0) / (b.0 - a.0);
                let p = desk(Vec2::new(lerp(a.1.x, b.1.x, s), lerp(a.1.y, b.1.y, s)));
                pet.pointer(Pointer::Move(p));
                hand = Some(p).filter(|_| has("hand"));
            }
        }
        if let Some(&(_, p)) = taps.last().filter(|p| p.0 <= t) {
            pet.pointer(Pointer::Down(desk(p)));
            pet.pointer(Pointer::Up(desk(p)));
            taps.pop();
        }
        if menu >= 0.0 && t >= menu {
            pet.menu();
            menu = -1.0;
        }
        if shut >= 0.0 && t >= shut {
            pet.menu_closed();
            shut = -1.0;
        }
        if let Some((_, next)) = cut.take_if(|c| c.0 <= t) {
            pet.play(next, 0.3);
        }
        let said = pet.words().map(str::to_string);
        tick(&mut pet, t, quiet || t < from);
        if pet.words().map(str::to_string) != said {
            if let Some(w) = pet.words() {
                println!("  {t:6.2}s says {w}");
            }
        }
        if pet.doing() != was {
            was = pet.doing();
            println!("  {t:6.2}s {was}  mood {:.1}", pet.mood.level);
        }
        if t < from && t > from - 0.6 {
            // Some things begin where others were seen last: sparks at the tip of a beak.
            pet.frame();
        }
        n += 1;
        let shot = t >= from + i as f32 * every && i < cells;
        let film = !frames.is_empty() && t >= from && n % 2 == 0;
        if shot || film {
            let start = std::time::Instant::now();
            let at = home + Vec2::new(if has("follow") { pet.pose().at.x * unit + pet.spot.x - home.x } else { 0.0 }, 0.0);
            let fr = pet.frame();
            let took = start.elapsed().as_secs_f64() * 1e3;
            slow = (slow.0 + took, slow.1.max(took), slow.2 + 1);
            let size = (fr.body.w, fr.body.h);
            if std::mem::replace(&mut last, size) != size {
                println!("  {t:6.2}s a picture of {} x {} pixels", size.0, size.1);
            }
            large = large.max(size);
            for c in [fr.body, fr.air] {
                for (i, _) in c.px.iter().enumerate().filter(|(_, p)| p[3] > 0) {
                    let (x, y) = (fr.x + (i % c.w) as i32 - home.x as i32, fr.y + (i / c.w) as i32 - home.y as i32);
                    all = [all[0].min(x), all[1].max(x), all[2].min(y), all[3].max(y)];
                }
            }
            // Where the picture's corner is in the cell.
            let (ox, oy) = (fr.x - (at.x + b[0] * unit) as i32, fr.y - (at.y - b[3] * unit) as i32);
            // And where the desktop's is.
            let (wx, wy) = (ox - fr.x, oy - fr.y);
            if shot {
                let (x, y) = ((i % cols) as i32 * (cw + 4), (i / cols) as i32 * (ch + 4));
                let clip = [x, y, x + cw, y + ch];
                sheet.paper(&wall, x + wx, y + wy, clip);
                sheet.lay(fr.body, x + ox, y + oy, clip);
                sheet.lay(fr.air, x + ox, y + oy, clip);
                if let Some(p) = hand {
                    let p = (p - at) / unit - Vec2::new(b[0], -b[3]);
                    mark(&mut sheet, Vec2::new(x as f32, y as f32) + p * unit, 0.10 * unit, clip);
                }
                i += 1;
            }
            if film {
                let mut one = Sheet::new(cw as usize, ch as usize, bg);
                one.paper(&wall, wx, wy, [0, 0, cw, ch]);
                one.lay(fr.body, ox, oy, [0, 0, cw, ch]);
                one.lay(fr.air, ox, oy, [0, 0, cw, ch]);
                one.save(&format!("{frames}/{:05}.png", n / 2));
            }
        }
        t += 1.0 / 60.0;
    }
    println!("{} pictures, {:.2} ms each, the slowest {:.2}; best {}, mood {:.1}", slow.2, slow.0 / slow.2.max(1) as f64, slow.1, pet.memory.catch_best, pet.mood.level);
    println!("the largest picture {} x {} pixels; something is seen from {} to {}, and from {} to {} (pixels from where it stood, y down)", large.0, large.1, all[0], all[1], all[2], all[3]);
    sheet.save(&get("out", &format!("shots/game-{name}.png")));
}

/// A ring where the pointer is.
fn mark(s: &mut Sheet, at: Vec2, r: f32, clip: [i32; 4]) {
    for y in ((at.y - 1.5 * r) as i32).max(clip[1])..((at.y + 1.5 * r) as i32).min(clip[3]) {
        for x in ((at.x - 1.5 * r) as i32).max(clip[0])..((at.x + 1.5 * r) as i32).min(clip[2]) {
            let d = (Vec2::new(x as f32, y as f32) - at).length() / r;
            if (d - 1.0).abs() < 0.35 || d < 0.3 {
                s.px[y as usize * s.w + x as usize] = if (d - 1.0).abs() < 0.16 || d < 0.3 { [210, 40, 90] } else { [255; 3] };
            }
        }
    }
}
