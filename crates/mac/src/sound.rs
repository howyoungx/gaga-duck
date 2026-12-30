//! Plays the sounds, on a thread of its own: opening a sound card may take a while, and the duck must not stand still for that.
//!
//! macOS calls for the next piece whenever it needs one, on a thread that belongs to it; what is to be heard lies in a mixer that both
//! can reach. It plays only while there is something to hear and a moment longer: a stream that runs, be it with silence, keeps
//! the computer from going to sleep. That moment begins already when the pointer stays at the duck, for wireless headphones need
//! half a second to wake up. Where there is no sound card, all goes on without a word.
use crate::mixer::{cook, Mixer, Shelf, Wave};
use gaga_core::synth::{Cue, Sound, RATE};
use objc2_audio_toolbox::*;
use objc2_core_audio_types::*;
use std::ffi::c_void;
use std::ptr::{null, null_mut, NonNull};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// So long after the last sound it stops playing; so long after it was last needed the card is given back.
const LINGER: Duration = Duration::from_secs(4);
const KEEP: Duration = Duration::from_secs(120);
/// Later than this a sound no longer belongs to what is seen, for example after the computer has slept.
const LATE: Duration = Duration::from_millis(400);
/// The pieces it is given: so many samples each, and so many that wait their turn. Together they are how late a sound begins.
const PIECE: usize = 512;
const PIECES: usize = 4;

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

/// Making a sound takes a few thousandths of a second. That must not hold up what is playing, nor the duck.
fn make(jobs: Vec<Job>, to: &Sender<Order>) {
    if jobs.is_empty() {
        return;
    }
    let to = to.clone();
    let _ = std::thread::Builder::new().spawn(move || {
        for j in jobs {
            let wave = cook(&j.wish.as_ref().map_or(Cue::new(j.sound, 1.0, 1.0), |w| w.cue), j.take);
            let _ = to.send(Order::Made(j, wave));
        }
    });
}

/// The end of the line in the hands of the duck. There is no thread before it is first needed.
#[derive(Default)]
pub struct Player {
    line: Option<Sender<Order>>,
    ready: Option<Instant>,
    warm: Option<Instant>,
}

impl Player {
    fn send(&mut self, o: Order) {
        let line = self.line.get_or_insert_with(|| {
            let (orders, inbox) = channel();
            let own = orders.clone();
            let _ = std::thread::Builder::new().spawn(move || Room::new(own).work(inbox));
            orders
        });
        let _ = line.send(o);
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

/// What is to be heard. (Held for the time of one piece at most, a few hundredths of a millisecond.)
static MIXER: LazyLock<Mutex<Mixer>> = LazyLock::new(Mutex::default);
/// A card is there and may have more; and how many pieces were ever asked for.
static OPEN: AtomicBool = AtomicBool::new(false);
static ASKED: AtomicU64 = AtomicU64::new(0);

fn mixer() -> MutexGuard<'static, Mixer> {
    MIXER.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where the sounds are played.
struct Room {
    line: Sender<Order>,
    shelf: Shelf,
    card: Option<Card>,
    /// When something was last to be heard; when the card was last needed, if only to be ready; when one was last looked for in
    /// vain; when all had to be quiet.
    heard: Instant,
    needed: Instant,
    missed: Option<Instant>,
    hushed: Option<Instant>,
}

impl Room {
    fn new(line: Sender<Order>) -> Self {
        let now = Instant::now();
        Room { line, shelf: Shelf::default(), card: None, heard: now, needed: now, missed: None, hushed: None }
    }

    fn work(mut self, inbox: Receiver<Order>) {
        loop {
            let wait = match &self.card {
                Some(c) if c.runs => Duration::from_millis(500),
                Some(_) => KEEP.saturating_sub(self.needed.elapsed()) + Duration::from_millis(1),
                None => Duration::from_secs(3600),
            };
            match inbox.recv_timeout(wait) {
                Ok(o) => self.take(o),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.rest();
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
                make(jobs, &self.line);
            }
            Order::Made(Job { wish: Some(w), .. }, wave) => self.play(wave, w),
            Order::Made(j, wave) => self.shelf.put(j.sound, wave),
            Order::Ready => {
                let jobs = TOUCHES.iter().flat_map(|s| self.stock(*s)).collect();
                make(jobs, &self.line);
                self.needed = Instant::now();
                self.open();
            }
            Order::Warm => {
                (self.heard, self.needed) = (Instant::now(), Instant::now());
                self.start();
            }
            Order::Hush => {
                self.hushed = Some(Instant::now());
                mixer().hush();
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
        if wave.is_empty() || due.elapsed() > LATE || hushed || !self.start() {
            return;
        }
        // What is mixed now is heard after the pieces that wait already.
        let wait = due.saturating_duration_since(Instant::now()).as_secs_f64() * RATE as f64;
        mixer().play(wave, &w.cue, w.volume, (wait as usize).saturating_sub(PIECE * (PIECES - 1)));
        (self.heard, self.needed) = (Instant::now(), Instant::now());
    }

    fn open(&mut self) -> bool {
        if self.card.is_none() && self.missed.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            self.card = Card::open();
            self.missed = self.card.is_none().then(Instant::now);
        }
        self.card.is_some()
    }
    fn start(&mut self) -> bool {
        if self.card.as_mut().is_some_and(|c| !c.lives()) {
            // It has gone without a word: another one, if there is one.
            self.card = None;
        }
        if !self.open() {
            return false;
        }
        let ok = self.card.as_mut().is_some_and(Card::start);
        if !ok {
            (self.card, self.missed) = (None, Some(Instant::now()));
        }
        ok
    }

    fn rest(&mut self) {
        let Some(c) = &mut self.card else { return };
        if !mixer().silent() {
            if c.lives() {
                (self.heard, self.needed) = (Instant::now(), Instant::now());
            } else {
                self.card = None;
                *mixer() = Mixer::default();
            }
        } else if self.heard.elapsed() > LINGER {
            c.stop();
            if self.needed.elapsed() > KEEP {
                self.card = None;
            }
        }
    }
}

/// The usual way out of the computer. When people plug in headphones, macOS changes over by itself.
struct Card {
    queue: AudioQueueRef,
    pieces: Vec<AudioQueueBufferRef>,
    runs: bool,
    /// They have been handed over once.
    primed: bool,
    /// How many pieces it had asked for when that was last looked at, and when that was.
    asked: (u64, Instant),
}

/// macOS has played this piece, and wants it filled anew.
unsafe extern "C-unwind" fn more(_: *mut c_void, queue: AudioQueueRef, piece: AudioQueueBufferRef) {
    if !OPEN.load(Ordering::Acquire) {
        return;
    }
    ASKED.fetch_add(1, Ordering::Relaxed);
    let b = &mut *piece;
    let out = std::slice::from_raw_parts_mut(b.mAudioData.as_ptr() as *mut [i16; 2], PIECE);
    mixer().fill(out);
    b.mAudioDataByteSize = size_of_val(out) as u32;
    AudioQueueEnqueueBuffer(queue, piece, 0, null());
}

impl Card {
    fn open() -> Option<Card> {
        const BYTES: u32 = 4;
        let mut format = AudioStreamBasicDescription {
            mSampleRate: RATE as f64,
            mFormatID: kAudioFormatLinearPCM,
            mFormatFlags: kAudioFormatFlagIsSignedInteger | kAudioFormatFlagIsPacked,
            mBytesPerPacket: BYTES,
            mFramesPerPacket: 1,
            mBytesPerFrame: BYTES,
            mChannelsPerFrame: 2,
            mBitsPerChannel: 16,
            mReserved: 0,
        };
        unsafe {
            let mut queue: AudioQueueRef = null_mut();
            // (Without a loop of ours it calls from a thread of its own.)
            if AudioQueueNewOutput(NonNull::from(&mut format), Some(more), null_mut(), None, None, 0, NonNull::from(&mut queue)) != 0 || queue.is_null() {
                return None;
            }
            let mut c = Card { queue, pieces: Vec::new(), runs: false, primed: false, asked: (0, Instant::now()) };
            for _ in 0..PIECES {
                let mut b: AudioQueueBufferRef = null_mut();
                if AudioQueueAllocateBuffer(queue, PIECE as u32 * BYTES, NonNull::from(&mut b)) != 0 || b.is_null() {
                    return None;
                }
                c.pieces.push(b);
            }
            Some(c)
        }
    }
    /// False: it does not work.
    fn start(&mut self) -> bool {
        if self.runs {
            return true;
        }
        OPEN.store(true, Ordering::Release);
        unsafe {
            if !std::mem::replace(&mut self.primed, true) {
                for b in &self.pieces {
                    more(null_mut(), self.queue, *b);
                }
            }
            self.runs = AudioQueueStart(self.queue, null()) == 0;
        }
        self.asked = (ASKED.load(Ordering::Relaxed), Instant::now());
        self.runs
    }
    /// Plays no more, but stays prepared.
    fn stop(&mut self) {
        if std::mem::take(&mut self.runs) {
            unsafe { AudioQueuePause(self.queue) };
        }
    }
    /// While it plays, it asks for more a hundred times a second. If it does not, it is of no use any more. (Some wireless
    /// headphones take their time to begin.)
    fn lives(&mut self) -> bool {
        let n = ASKED.load(Ordering::Relaxed);
        if !self.runs || n != self.asked.0 {
            self.asked = (n, Instant::now());
        }
        self.asked.1.elapsed() < Duration::from_secs(3)
    }
}

impl Drop for Card {
    fn drop(&mut self) {
        OPEN.store(false, Ordering::Release);
        unsafe { AudioQueueDispose(self.queue, true) };
    }
}
