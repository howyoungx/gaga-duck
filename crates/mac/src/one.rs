//! There is only one GAGA. Started again, the program calls the one that is there: a file that only one can lock says whether there
//! is one, and a word that all programs of this login can hear calls it.
use crate::first::number;
use objc2_foundation::{ns_string, NSDistributedNotificationCenter, NSString};
use std::fs::{File, TryLockError};
use std::io::{Read, Seek, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const VERSION: isize = number(env!("CARGO_PKG_VERSION"));
/// So long a newer version waits for the older one to save and to go.
const PATIENCE: Duration = Duration::from_secs(12);

pub fn unix() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// The place that only one can have, as long as this lives.
pub struct Place(#[allow(dead_code)] Option<File>);

/// None: somebody is there and knows, or there is nothing to do.
pub fn claim(folder: &Path) -> Option<Place> {
    let (began, quit) = (unix(), std::env::args().any(|a| a == "--quit"));
    let _ = std::fs::create_dir_all(folder);
    let file = File::options().read(true).write(true).create(true).truncate(false).open(folder.join("gaga.lock"));
    // Where nothing can be written there can be two of them. Better than none.
    let Ok(mut file) = file else { return (!quit).then_some(Place(None)) };
    let mut free = !matches!(file.try_lock(), Err(TryLockError::WouldBlock));
    if !free {
        let mut theirs = String::new();
        let _ = file.read_to_string(&mut theirs);
        let older = theirs.trim().parse::<isize>().is_ok_and(|v| v < VERSION);
        let word = format!("{} {VERSION} {began:.3}", if quit { "quit" } else { "show" });
        unsafe {
            NSDistributedNotificationCenter::defaultCenter().postNotificationName_object_userInfo_deliverImmediately(
                ns_string!("com.nm-technology.gaga.call"), Some(&NSString::from_str(&word)), None, true,
            );
        }
        let since = Instant::now();
        // The word is on its way for a moment; and the one that is there may have been about to go.
        let limit = if older || quit { PATIENCE } else { Duration::from_millis(400) };
        while !free && since.elapsed() < limit {
            std::thread::sleep(Duration::from_millis(40));
            free = file.try_lock().is_ok();
        }
    }
    if quit || !free {
        return None;
    }
    let _ = file.set_len(0).and_then(|_| file.rewind()).and_then(|_| write!(file, "{VERSION}")).and_then(|_| file.flush());
    Some(Place(Some(file)))
}

/// What one that was started later has said: whether it was to end us, its version, and how long ago it began.
pub fn word(s: &str) -> Option<(bool, isize, f64)> {
    let mut w = s.split(' ');
    let (what, version, began) = (w.next()?, w.next()?.parse().ok()?, w.next()?.parse::<f64>().ok()?);
    Some((what == "quit", version, (unix() - began).clamp(0.0, 60.0)))
}

/// Ends this process here and now. Everything worth keeping is on the disk already, and nothing that hangs can hold it back.
pub fn end(code: i32) -> ! {
    extern "C" {
        fn _exit(code: i32) -> !;
    }
    unsafe { _exit(code) }
}
