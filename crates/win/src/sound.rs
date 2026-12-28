//! Plays the sounds, on a thread of its own: opening a sound card may take half a second, and the duck must not stand
//! still for that.
//!
//! The first press has to be heard at once, too. So the card is prepared whenever the pointer comes near the duck, and
//! waits half an hour for the next time without playing. It plays only while there is something to hear and a moment
//! longer: a stream that runs, be it with silence, keeps the computer from going to sleep. That moment begins already when the
//! pointer stays at the duck: wireless headphones and screens with speakers doze while nothing is played, and need
//! half a second to wake up. The first 嘎 would be over by then.
use crate::mixer::{cook, Mixer, Shelf, Wave};
use gaga_core::synth::{Cue, Sound, RATE};
use std::ffi::c_void;
use std::mem::transmute_copy;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Media::Audio::WAVEFORMATEX;
use windows_sys::Win32::System::Com::*;
use windows_sys::Win32::System::Threading::*;

/// So long after the last sound the card stops playing.
const LINGER: Duration = Duration::from_secs(4);
/// So long after the last sound, and after the pointer was last seen near the duck, it is given back. (To wait costs next
/// to nothing; opened anew, some cards are half a second late.)
const KEEP: Duration = Duration::from_secs(1800);
/// Later than this a sound no longer belongs to what is seen, for example after the computer has slept.
const LATE: Duration = Duration::from_millis(400);

/// What fingers on the duck may need: made as soon as the pointer comes near, so that the first press is not late.
const TOUCHES: [Sound; 5] = [Sound::SquishIn, Sound::Ga, Sound::Quack, Sound::Flap, Sound::Thud];

struct Wish {
    cue: Cue,
    volume: f32,
    sent: Instant,
}

/// A sound that has to be made, by its number: for the shelf, or for somebody who waits for it.
struct Job {
    sound: Sound,
    take: u32,
    wish: Option<Wish>,
}

enum Order {
    Play(Wish),
    Made(Job, Wave),
    Ready,
    Warm,
    Hush,
}

/// Wakes the thread: there are orders, or the card has room for more.
#[derive(Clone, Copy)]
struct Bell(HANDLE);
// An event may be used from any thread.
unsafe impl Send for Bell {}

impl Bell {
    fn ring(self) {
        unsafe { SetEvent(self.0) };
    }
}

/// How long it took from the wish for a sound until the card had the beginning of it, in seconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lag {
    pub sounds: u32,
    pub all: f32,
    pub worst: f32,
}

#[derive(Clone)]
struct Line {
    orders: Sender<Order>,
    bell: Bell,
    lag: Arc<Mutex<Lag>>,
}

impl Line {
    fn send(&self, o: Order) {
        let _ = self.orders.send(o);
        self.bell.ring();
    }
    /// Making a sound takes a few thousandths of a second. That must not hold up what is playing, nor the duck.
    fn cook(&self, jobs: Vec<Job>) {
        if jobs.is_empty() {
            return;
        }
        let line = self.clone();
        let _ = std::thread::Builder::new().spawn(move || {
            // Somebody may be waiting for the first of them, on a computer that has much else to do.
            unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST) };
            for j in jobs {
                let wave = cook(&j.wish.as_ref().map_or(Cue::new(j.sound, 1.0, 1.0), |w| w.cue), j.take);
                line.send(Order::Made(j, wave));
            }
        });
    }
}

/// The end of the line in the hands of the duck. There is no thread before it is first needed.
#[derive(Default)]
pub struct Player {
    line: Option<Line>,
    ready: Option<Instant>,
    warm: Option<Instant>,
}

impl Player {
    fn send(&mut self, o: Order) {
        self.line.get_or_insert_with(|| {
            let (orders, inbox) = channel();
            let line = Line { orders, bell: Bell(unsafe { CreateEventW(null(), 0, 0, null()) }), lag: Arc::default() };
            let own = line.clone();
            let _ = std::thread::Builder::new().spawn(move || Room::new(own).work(inbox));
            line
        });
        if let Some(l) = &self.line {
            l.send(o);
        }
    }
    pub fn play(&mut self, cue: Cue, volume: f32) {
        self.send(Order::Play(Wish { cue, volume, sent: Instant::now() }));
    }
    /// The pointer moves over the duck: any moment now there may be something to hear.
    pub fn ready(&mut self) {
        if due(&mut self.ready) {
            self.send(Order::Ready);
        }
    }
    /// It stays there: what is to be heard may come any moment.
    pub fn warm(&mut self) {
        if due(&mut self.warm) {
            self.send(Order::Warm);
        }
    }
    /// Of the sounds since this was last asked.
    pub fn lag(&self) -> Lag {
        self.line.as_ref().and_then(|l| l.lag.lock().ok().map(|mut g| std::mem::take(&mut *g))).unwrap_or_default()
    }
    /// Not a sound more.
    pub fn hush(&mut self) {
        if self.line.is_some() {
            self.send(Order::Hush);
        }
    }
}

/// Once a second is enough.
fn due(last: &mut Option<Instant>) -> bool {
    let yes = last.is_none_or(|t| t.elapsed() > Duration::from_secs(1));
    if yes {
        *last = Some(Instant::now());
    }
    yes
}

/// Where the sounds are played.
struct Room {
    line: Line,
    shelf: Shelf,
    mixer: Mixer,
    card: Option<Card>,
    /// When something was last to be heard; when the card was last needed, if only to be ready; when one was last looked
    /// for in vain; when all had to be quiet.
    heard: Instant,
    needed: Instant,
    missed: Option<Instant>,
    hushed: Option<Instant>,
    /// When those sounds were wished for of which the card has nothing yet.
    fresh: Vec<Instant>,
}

impl Room {
    fn new(line: Line) -> Self {
        // (Not hushed since now: the first sound was wished for before there was this thread.)
        let now = Instant::now();
        Room { line, shelf: Shelf::default(), mixer: Mixer::default(), card: None, heard: now, needed: now, missed: None, hushed: None, fresh: Vec::new() }
    }

    fn work(mut self, inbox: Receiver<Order>) {
        unsafe {
            CoInitializeEx(null(), COINIT_MULTITHREADED as u32);
            SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
        }
        loop {
            let wait = match &self.card {
                // It rings for more every hundredth of a second. If it has gone without a word, we look by ourselves.
                Some(c) if c.runs => 200,
                Some(_) => (KEEP.saturating_sub(self.needed.elapsed())).as_millis() as u32 + 1,
                None => INFINITE,
            };
            unsafe { WaitForSingleObject(self.line.bell.0, wait) };
            while let Ok(o) = inbox.try_recv() {
                self.take(o);
            }
            self.feed();
        }
    }

    fn take(&mut self, o: Order) {
        match o {
            Order::Play(w) => {
                let (sound, mut jobs) = (w.cue.sound, Vec::new());
                // How flesh rings, or how tired its throat is, belongs to this moment: what lies ready will not do.
                let ready = if w.cue.special() { None } else { self.shelf.take(sound) };
                match ready {
                    Some(wave) => self.play(wave, w),
                    None => jobs.push(Job { sound, take: self.shelf.number(sound), wish: Some(w) }),
                }
                jobs.extend(self.stock(sound));
                self.line.cook(jobs);
            }
            Order::Made(Job { wish: Some(w), .. }, wave) => self.play(wave, w),
            Order::Made(j, wave) => self.shelf.put(j.sound, wave),
            Order::Ready => {
                let jobs = TOUCHES.iter().flat_map(|s| self.stock(*s)).collect();
                self.line.cook(jobs);
                self.needed = Instant::now();
                // Headphones may have been plugged in since. (While it plays, that is looked after anyway.)
                if self.card.as_mut().is_some_and(|c| !c.runs && !c.is_usual()) {
                    self.card = None;
                }
                self.open();
            }
            Order::Warm => {
                (self.heard, self.needed) = (Instant::now(), Instant::now());
                // It begins with a little silence, and nothing after that.
                if self.open() && self.card.as_mut().is_some_and(|c| !c.runs && c.feed(&mut self.mixer).is_none()) {
                    self.card = None;
                }
            }
            Order::Hush => {
                self.hushed = Some(Instant::now());
                self.mixer.hush();
                self.fresh.clear();
            }
        }
    }

    /// What has to be made for the next times.
    fn stock(&mut self, sound: Sound) -> Vec<Job> {
        self.shelf.missing(sound).into_iter().map(|take| Job { sound, take, wish: None }).collect()
    }

    fn play(&mut self, wave: Wave, w: Wish) {
        let due = w.sent + Duration::from_secs_f32(w.cue.delay.max(0.0));
        // One that was still being made when all had to be quiet is not wanted any more.
        let hushed = self.hushed.is_some_and(|h| w.sent < h);
        if wave.is_empty() || due.elapsed() > LATE || hushed || !self.open() {
            return;
        }
        // The next sample we write is heard after those the card has already.
        let ahead = self.card.as_ref().map_or(0, Card::queued);
        let wait = due.saturating_duration_since(Instant::now()).as_secs_f64() * RATE as f64;
        self.mixer.play(wave, &w.cue, w.volume, (wait as usize).saturating_sub(ahead));
        if w.cue.delay <= 0.0 {
            self.fresh.push(w.sent);
        }
    }

    fn open(&mut self) -> bool {
        if self.card.is_none() && self.missed.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            self.card = unsafe { Card::open(self.line.bell.0) };
            self.missed = self.card.is_none().then(Instant::now);
        }
        self.card.is_some()
    }

    fn feed(&mut self) {
        let Some(c) = &mut self.card else { return };
        if self.mixer.silent() {
            if self.heard.elapsed() > LINGER {
                c.stop();
            }
            if self.needed.elapsed() > KEEP {
                self.card = None;
            }
            return;
        }
        let mut given = c.feed(&mut self.mixer);
        if given.is_none() {
            // Unplugged, or another one has become the usual one: what is still to be heard goes on there.
            self.card = None;
            self.open();
            given = self.card.as_mut().and_then(|c| c.feed(&mut self.mixer));
        }
        (self.heard, self.needed) = (Instant::now(), Instant::now());
        match given {
            Some(0) => {}
            Some(_) => {
                if let Ok(mut l) = self.line.lag.lock() {
                    for s in self.fresh.drain(..).map(|t| t.elapsed().as_secs_f32()) {
                        *l = Lag { sounds: l.sounds + 1, all: l.all + s, worst: l.worst.max(s) };
                    }
                }
            }
            None => {
                (self.card, self.mixer) = (None, Mixer::default());
                self.fresh.clear();
            }
        }
    }
}

/// Windows' sound objects are COM: each is a pointer to a table of functions. These few are called by their place in
/// it, as written down in mmdeviceapi.h and audioclient.h.
struct Com(*mut c_void);

impl Com {
    unsafe fn slot<F: Copy>(&self, i: usize) -> F {
        let table = *(self.0 as *mut *const *const c_void);
        transmute_copy(&*table.add(i))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { (self.slot::<unsafe extern "system" fn(*mut c_void) -> u32>(2))(self.0) };
    }
}

const ENUMERATOR: GUID = GUID::from_u128(0xbcde0395_e52f_467c_8e3d_c4579291692e);
const IID_ENUMERATOR: GUID = GUID::from_u128(0xa95664d2_9614_4f35_a746_de8db63617e6);
const IID_CLIENT: GUID = GUID::from_u128(0x1cb9ad4c_dbfa_4c32_b178_c2f568a703b2);
const IID_RENDER: GUID = GUID::from_u128(0xf294acfc_3146_4483_a7bf_addca7c260e2);

/// Rings the bell when there is room; turns our samples into whatever the card wants, with some care.
const FLAGS: u32 = 0x0004_0000 | 0x8000_0000 | 0x0800_0000;
/// As short as shared cards allow: this is how late a sound begins. In units of 100 ns.
const BUFFER: i64 = 20 * 10_000;

type Hr = i32;

struct Card {
    render: Com,
    client: Com,
    /// Samples it takes at most.
    size: u32,
    name: Vec<u16>,
    looked: Instant,
    runs: bool,
}

/// The device people hear things from now, and its name.
unsafe fn device() -> Option<(Com, Vec<u16>)> {
    let mut p = null_mut();
    if CoCreateInstance(&ENUMERATOR, null_mut(), CLSCTX_ALL, &IID_ENUMERATOR, &mut p) < 0 {
        return None;
    }
    let all = Com(p);
    let mut p = null_mut();
    // 0, 1: for hearing, for music and films.
    let get: unsafe extern "system" fn(*mut c_void, i32, i32, *mut *mut c_void) -> Hr = all.slot(4);
    if get(all.0, 0, 1, &mut p) < 0 {
        return None;
    }
    let d = Com(p);
    let mut s: *mut u16 = null_mut();
    let id: unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> Hr = d.slot(5);
    if id(d.0, &mut s) < 0 {
        return None;
    }
    let len = (0..).take_while(|i| *s.add(*i) != 0).count();
    let name = std::slice::from_raw_parts(s, len).to_vec();
    CoTaskMemFree(s as _);
    Some((d, name))
}

impl Card {
    unsafe fn open(bell: HANDLE) -> Option<Card> {
        let (d, name) = device()?;
        let mut p = null_mut();
        let activate: unsafe extern "system" fn(*mut c_void, *const GUID, u32, *const c_void, *mut *mut c_void) -> Hr = d.slot(3);
        if activate(d.0, &IID_CLIENT, CLSCTX_ALL, null(), &mut p) < 0 {
            return None;
        }
        let client = Com(p);
        // 1: plain numbers.
        let format = WAVEFORMATEX { wFormatTag: 1, nChannels: 2, nSamplesPerSec: RATE, nAvgBytesPerSec: RATE * 4, nBlockAlign: 4, wBitsPerSample: 16, cbSize: 0 };
        let init: unsafe extern "system" fn(*mut c_void, i32, u32, i64, i64, *const WAVEFORMATEX, *const GUID) -> Hr = client.slot(3);
        let bell_at: unsafe extern "system" fn(*mut c_void, HANDLE) -> Hr = client.slot(13);
        let size_of: unsafe extern "system" fn(*mut c_void, *mut u32) -> Hr = client.slot(4);
        let service: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> Hr = client.slot(14);
        let (mut size, mut p) = (0, null_mut());
        // 0: together with all other programs.
        if init(client.0, 0, FLAGS, BUFFER, 0, &format, null()) < 0
            || bell_at(client.0, bell) < 0
            || size_of(client.0, &mut size) < 0
            || service(client.0, &IID_RENDER, &mut p) < 0
        {
            return None;
        }
        Some(Card { render: Com(p), client, size, name, looked: Instant::now(), runs: false })
    }

    /// Samples it has and nobody has heard yet.
    fn queued(&self) -> usize {
        let mut n = 0;
        unsafe {
            let padding: unsafe extern "system" fn(*mut c_void, *mut u32) -> Hr = self.client.slot(6);
            if padding(self.client.0, &mut n) < 0 { 0 } else { n as usize }
        }
    }

    /// People still hear things from this one.
    fn is_usual(&mut self) -> bool {
        self.looked = Instant::now();
        unsafe { device() }.is_some_and(|d| d.1 == self.name)
    }

    /// Fills it up, and tells how many samples that were. None: it is of no use any more. It gets no silence to play:
    /// the next sound would have to wait behind that.
    fn feed(&mut self, m: &mut Mixer) -> Option<u32> {
        if self.looked.elapsed() > Duration::from_secs(1) && !self.is_usual() {
            return None;
        }
        unsafe {
            let room = self.size.saturating_sub(self.queued() as u32);
            if room > 0 {
                let mut p = null_mut();
                let get: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> Hr = self.render.slot(3);
                let give: unsafe extern "system" fn(*mut c_void, u32, u32) -> Hr = self.render.slot(4);
                if get(self.render.0, room, &mut p) < 0 {
                    return None;
                }
                m.fill(std::slice::from_raw_parts_mut(p as *mut [i16; 2], room as usize));
                if give(self.render.0, room, 0) < 0 {
                    return None;
                }
            }
            if !self.runs {
                // Only now: started empty, it would crackle.
                let start: unsafe extern "system" fn(*mut c_void) -> Hr = self.client.slot(10);
                self.runs = start(self.client.0) >= 0;
            }
            self.runs.then_some(room)
        }
    }

    /// Plays no more, but stays prepared.
    fn stop(&mut self) {
        if std::mem::take(&mut self.runs) {
            unsafe {
                let stop: unsafe extern "system" fn(*mut c_void) -> Hr = self.client.slot(11);
                let forget: unsafe extern "system" fn(*mut c_void) -> Hr = self.client.slot(12);
                stop(self.client.0);
                forget(self.client.0);
            }
        }
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        self.stop();
    }
}
