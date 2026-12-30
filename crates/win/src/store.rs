//! The file it remembers everything in: how it survives power cuts, cleaning programs and curious people.
//!
//! A new version is written beside the old one, down to the disk, and then takes its place in one go; there is never
//! a moment without a whole file. Now and then the old one is kept as a copy. Whatever goes wrong here, the duck lives on
//! without: people are told in plain words, and nobody is stopped.
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The file itself, then its older copies, the newest first.
const FILES: [&str; 4] = ["gaga.save", "gaga.save.1", "gaga.save.2", "gaga.save.3"];
const NEW: &str = "gaga.save.new";
/// The copies are at least this far apart: three from the same minute would all have the same fault.
const APART: Duration = Duration::from_secs(3600);
/// The last line. A file without it was cut off.
const END: &str = "end";

/// Why it cannot remember. There are as many kinds as there are things people can do about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// There is no room on the disk.
    Full,
    /// It may not write there.
    Shut,
    /// There were files, and not one of them can be read any more.
    Broken,
}

impl Trouble {
    fn of(e: &io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Trouble::Full,
            _ => Trouble::Shut,
        }
    }
    /// For its menu and for the icon beside the clock.
    pub fn words(self) -> &'static str {
        match self {
            Trouble::Full => "电脑的盘满了，新的事存不下来",
            Trouble::Shut if cfg!(target_os = "macos") => "新的事存不下来：写不进 资源库/Application Support/GAGA",
            Trouble::Broken if cfg!(target_os = "macos") => "以前的存档读不出来了，原件在 资源库/Application Support/GAGA",
            Trouble::Shut => r"新的事存不下来：写不进 %APPDATA%\GAGA",
            Trouble::Broken => r"以前的存档读不出来了，原件在 %APPDATA%\GAGA",
        }
    }
}

/// What there is from last time.
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    All(String),
    /// It is the first start ever.
    Nothing,
    Broken,
}

/// What stands in the file, if all of it is there.
fn whole(bytes: Vec<u8>) -> Option<String> {
    let text = String::from_utf8(bytes).ok()?;
    // An editor may have put a mark in front.
    let text = text.trim_start_matches('\u{feff}');
    let ok = text.starts_with("gaga ") && !text.contains('\0') && text.lines().rev().map(str::trim).find(|l| !l.is_empty()) == Some(END);
    ok.then(|| text.to_string())
}

struct Folder(PathBuf);

impl Folder {
    fn read(&self, name: &str) -> Option<String> {
        let file = self.0.join(name);
        // Somebody may have his hand on it just now. To take an older copy for that would be a pity.
        whole(patiently(rest, || fs::read(&file)).ok()?)
    }
    fn newest(&self) -> Kept {
        if let Some(t) = FILES.iter().find_map(|n| self.read(n)) {
            return Kept::All(t);
        }
        let there: Vec<_> = FILES.iter().filter(|n| self.0.join(n).exists()).collect();
        for n in &there {
            // Not written over: somebody who knows about files may still find something in there.
            let _ = fs::rename(self.0.join(n), self.0.join(format!("{n}.bad")));
        }
        if there.is_empty() { Kept::Nothing } else { Kept::Broken }
    }
    fn write(&self, text: &str) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let new = self.0.join(NEW);
        let mut f = File::create(&new)?;
        f.write_all(text.as_bytes())?;
        f.write_all(format!("{END}\n").as_bytes())?;
        f.sync_all()?;
        drop(f);
        self.keep_a_copy();
        swap(&new, &self.0.join(FILES[0]), rest)
    }
    /// Only a whole file is worth keeping; a broken one must not push the good copies out.
    fn keep_a_copy(&self) {
        let age = fs::metadata(self.0.join(FILES[1])).and_then(|m| m.modified()).ok().map(|t| t.elapsed().unwrap_or(APART));
        if age.is_some_and(|a| a < APART) || self.read(FILES[0]).is_none() {
            return;
        }
        for i in (0..FILES.len() - 1).rev() {
            let _ = swap(&self.0.join(FILES[i]), &self.0.join(FILES[i + 1]), rest);
        }
    }
}

/// Moves a file to where another one may be. Somebody may have made that one read-only.
fn swap(from: &Path, to: &Path, wait: impl FnMut(u64)) -> io::Result<()> {
    patiently(wait, || {
        let done = fs::rename(from, to);
        if let (Err(_), Ok(m)) = (&done, fs::metadata(to)) {
            let mut p = m.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            p.set_readonly(false);
            let _ = fs::set_permissions(to, p);
        }
        done
    })
}

/// Tries it again and again for a moment. A virus scanner, or a program that copies folders to a server, may have its hand
/// on a file just now: that passes. `wait`: so many milliseconds.
fn patiently<T>(mut wait: impl FnMut(u64), mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    for ms in [0, 20, 40, 80, 160] {
        match f() {
            Err(e) if e.kind() != io::ErrorKind::NotFound => wait(ms),
            done => return done,
        }
    }
    f()
}
fn rest(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// Writes in the background, because a disk may take its time and the duck must not stand still for that.
#[derive(Clone)]
pub struct Store {
    /// With the number of the last text that was written.
    folder: Arc<Mutex<(Folder, u64)>>,
    count: u64,
    /// The newest text that nobody has begun with, and its number; and whether there is somebody at work.
    waits: Arc<Mutex<(Option<(u64, String)>, bool)>>,
    /// See `trouble`. Apart from the folder, which is taken as long as the disk is at work.
    failed: Arc<Mutex<Option<(Trouble, u32)>>>,
}

impl Store {
    pub fn new(folder: PathBuf) -> Self {
        Store { folder: Arc::new(Mutex::new((Folder(folder), 0))), count: 0, waits: Arc::default(), failed: Arc::default() }
    }
    pub fn read(&self) -> Kept {
        self.folder.lock().unwrap().0.newest()
    }
    /// The last text could not be written: why, and how many times in a row that has happened now.
    pub fn trouble(&self) -> Option<(Trouble, u32)> {
        *self.failed.lock().unwrap()
    }
    fn put(&self, n: u64, text: &str) {
        let mut f = self.folder.lock().unwrap();
        // Two writers may overtake each other: the older text is dropped then.
        if n > f.1 {
            f.1 = n;
            let why = f.0.write(text).err().map(|e| Trouble::of(&e));
            let mut failed = self.failed.lock().unwrap();
            *failed = why.map(|w| (w, failed.map_or(1, |(_, times)| times + 1)));
        }
    }
    pub fn write(&mut self, text: String) {
        self.count += 1;
        let mut w = self.waits.lock().unwrap();
        w.0 = Some((self.count, text));
        // A disk may hang for minutes. One waits for it then, with the newest text, and not one more every minute.
        if w.1 {
            return;
        }
        let s = self.clone();
        w.1 = std::thread::Builder::new().spawn(move || while let Some((n, text)) = s.next() { s.put(n, &text) }).is_ok();
    }
    fn next(&self) -> Option<(u64, String)> {
        let mut w = self.waits.lock().unwrap();
        w.1 = w.0.is_some();
        w.0.take()
    }
    /// Comes back when it is on the disk.
    pub fn write_now(&mut self, text: String) {
        self.count += 1;
        self.put(self.count, &text);
    }
    /// Comes back when everything is on the disk, or after so long.
    pub fn settle(&self, limit: Duration) {
        let since = Instant::now();
        while since.elapsed() < limit && !self.folder.try_lock().is_ok_and(|f| f.1 >= self.count) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    struct Temp(Folder);

    impl Temp {
        fn new(name: &str) -> Self {
            let d = std::env::temp_dir().join(format!("gaga-store-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            Temp(Folder(d))
        }
        fn put(&self, name: &str, bytes: &[u8]) {
            fs::create_dir_all(&self.0 .0).unwrap();
            fs::write(self.0 .0.join(name), bytes).unwrap();
        }
        /// As if the newest copy were two hours old.
        fn later(&self) {
            if let Ok(f) = File::options().write(true).open(self.0 .0.join(FILES[1])) {
                f.set_modified(SystemTime::now() - 2 * APART).unwrap();
            }
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0 .0);
        }
    }

    fn mood(f: &Folder) -> Option<String> {
        let Kept::All(t) = f.newest() else { return None };
        t.lines().find_map(|l| l.strip_prefix("mood ").map(str::to_string))
    }

    #[test]
    fn what_was_written_comes_back_and_old_ones_are_kept() {
        let d = Temp::new("keep");
        assert_eq!(d.0.newest(), Kept::Nothing);
        for i in 0..7 {
            d.0.write(&format!("gaga 1\nmood {i}\n")).unwrap();
            assert_eq!(mood(&d.0), Some(i.to_string()));
            d.later();
        }
        for (name, want) in FILES.iter().zip(["6", "5", "4", "3"]) {
            assert!(d.0.read(name).unwrap().contains(&format!("mood {want}\n")), "{name}");
        }
        assert!(!d.0 .0.join(NEW).exists());
    }

    #[test]
    fn copies_are_not_all_from_the_same_minute() {
        let d = Temp::new("apart");
        for i in 0..5 {
            d.0.write(&format!("gaga 1\nmood {i}\n")).unwrap();
        }
        assert!(d.0.read(FILES[1]).unwrap().contains("mood 0\n"));
        assert!(d.0.read(FILES[2]).is_none());
    }

    #[test]
    fn broken_files_are_passed_over() {
        let d = Temp::new("broken");
        d.0.write("gaga 1\nmood 1\n").unwrap();
        d.later();
        d.0.write("gaga 1\nmood 2\n").unwrap();
        let good = fs::read(d.0 .0.join(FILES[0])).unwrap();
        for bad in [&b""[..], &good[..good.len() / 2], &[0; 40], b"\xff\xfe\x00gaga 1\nend\n", b"hello\nend\n"] {
            d.put(FILES[0], bad);
            assert_eq!(mood(&d.0).as_deref(), Some("1"), "{bad:?}");
        }
        // It is replaced, and does not end up among the copies.
        d.later();
        d.0.write("gaga 1\nmood 3\n").unwrap();
        assert_eq!(mood(&d.0).as_deref(), Some("3"));
        assert!(d.0.read(FILES[1]).unwrap().contains("mood 1\n"));
    }

    #[test]
    fn nothing_that_can_be_read_is_a_new_beginning() {
        let d = Temp::new("lost");
        for (i, n) in FILES.iter().enumerate() {
            d.put(n, &[1, 2, i as u8]);
        }
        assert_eq!(d.0.newest(), Kept::Broken);
        // Life goes on, and what was there is still there for whoever can make something of it.
        d.0.write("gaga 1\nmood 9\n").unwrap();
        assert_eq!(mood(&d.0).as_deref(), Some("9"));
        for (i, n) in FILES.iter().enumerate() {
            assert_eq!(fs::read(d.0 .0.join(format!("{n}.bad"))).unwrap(), [1, 2, i as u8]);
        }
        // Only copies are left, and they are broken: that is no first start either.
        let d = Temp::new("copies");
        d.put(FILES[2], b"");
        assert_eq!(d.0.newest(), Kept::Broken);
        assert_eq!(d.0.newest(), Kept::Nothing);
    }

    /// What `s` says after it has written once more.
    fn then(s: &mut Store) -> Option<(Trouble, u32)> {
        s.write_now("gaga 1\nmood 7\n".into());
        s.trouble()
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn a_full_disk_is_told_and_does_no_harm() {
        let d = Temp::new("full");
        d.0.write("gaga 1\nmood 1\n").unwrap();
        // Whatever is written there finds no room.
        std::os::unix::fs::symlink("/dev/full", d.0 .0.join(NEW)).unwrap();
        let mut s = Store::new(d.0 .0.clone());
        assert_eq!([then(&mut s), then(&mut s)], [Some((Trouble::Full, 1)), Some((Trouble::Full, 2))]);
        assert_eq!(mood(&d.0).as_deref(), Some("1"));
        // Somebody has made room.
        fs::remove_file(d.0 .0.join(NEW)).unwrap();
        assert_eq!(then(&mut s), None);
        assert_eq!(mood(&d.0).as_deref(), Some("7"));
    }

    #[test]
    fn a_place_it_may_not_write_to_is_told() {
        let d = Temp::new("shut");
        // Where its folder should be there is a file; even so there has to be a start.
        d.put("GAGA", b"");
        let mut s = Store::new(d.0 .0.join("GAGA"));
        assert_eq!(s.read(), Kept::Nothing);
        assert_eq!([then(&mut s), then(&mut s)], [Some((Trouble::Shut, 1)), Some((Trouble::Shut, 2))]);
        fs::remove_file(d.0 .0.join("GAGA")).unwrap();
        assert_eq!(then(&mut s), None);
    }

    #[test]
    fn a_disk_that_hangs_is_waited_for_by_one() {
        let d = Temp::new("hangs");
        let mut s = Store::new(d.0 .0.clone());
        // As long as this is held, no writer gets on.
        let disk = s.folder.clone();
        let stuck = disk.lock().unwrap();
        for i in 0..9 {
            s.write(format!("gaga 1\nmood {i}\n"));
            std::thread::sleep(Duration::from_millis(5));
        }
        // (The one here, the one in its hands, and that of the writer.)
        assert!(Arc::strong_count(&s.folder) <= 3, "{} hold on to it", Arc::strong_count(&s.folder));
        s.settle(Duration::from_millis(50));
        drop(stuck);
        s.settle(Duration::from_secs(5));
        assert_eq!(mood(&d.0).as_deref(), Some("8"));
        // And it goes on: the next one finds somebody, too.
        s.write("gaga 1\nmood 20\n".into());
        s.settle(Duration::from_secs(5));
        assert_eq!(mood(&d.0).as_deref(), Some("20"));
        // Whoever has to be sure does not wait for what is older.
        s.write("gaga 1\nmood 21\n".into());
        s.write_now("gaga 1\nmood 22\n".into());
        s.settle(Duration::from_secs(5));
        assert_eq!(mood(&d.0).as_deref(), Some("22"));
    }

    #[test]
    fn it_says_so_in_few_words() {
        for t in [Trouble::Full, Trouble::Shut, Trouble::Broken] {
            // Windows cuts what an icon says after 127 letters, and nobody reads that much either.
            assert!(t.words().chars().count() < 40 && !t.words().contains(r"\\"), "{}", t.words());
        }
    }

    #[test]
    fn changed_by_hand_is_fine() {
        let d = Temp::new("hand");
        d.put(FILES[0], "\u{feff}gaga 1\r\nmood 55\r\nend\r\n\r\n".as_bytes());
        assert_eq!(mood(&d.0).as_deref(), Some("55"));
    }

    #[test]
    fn a_read_only_file_does_not_stop_it() {
        let d = Temp::new("locked");
        d.0.write("gaga 1\nmood 1\n").unwrap();
        let p = d.0 .0.join(FILES[0]);
        let mut m = fs::metadata(&p).unwrap().permissions();
        m.set_readonly(true);
        fs::set_permissions(&p, m).unwrap();
        d.0.write("gaga 1\nmood 2\n").unwrap();
        assert_eq!(mood(&d.0).as_deref(), Some("2"));
    }

    #[test]
    #[cfg(unix)]
    fn waits_until_others_take_their_hands_off() {
        use std::os::unix::fs::PermissionsExt;
        let d = Temp::new("held");
        d.0.write("gaga 1\nmood 1\n").unwrap();
        let hold = |how| fs::set_permissions(&d.0 .0, fs::Permissions::from_mode(how)).unwrap();
        let (new, file) = (d.0 .0.join(NEW), d.0 .0.join(FILES[0]));
        // Nobody looks at a clock here: on a busy computer a moment may take a second. They let go after the third time it
        // has waited; or never.
        for (after, done) in [(3, true), (usize::MAX, false)] {
            d.put(NEW, b"gaga 1\nmood 2\nend\n");
            hold(0o555);
            let mut waits = vec![];
            let ok = swap(&new, &file, |ms| {
                waits.push(ms);
                if waits.len() == after {
                    hold(0o755);
                }
            });
            hold(0o755);
            // (To some, like root, nothing is ever closed: they do not wait at all.)
            assert!(waits.is_empty() || ok.is_ok() == done && waits.len() == after.min(5), "{waits:?} {ok:?}");
            // A program that wants to end waits for this.
            assert!(waits.iter().sum::<u64>() < 500, "{waits:?}");
            assert_eq!(mood(&d.0).as_deref(), Some("2"));
        }
        // What is not there is not waited for.
        assert!(swap(&d.0 .0.join("nothing"), &file, |ms| panic!("waits {ms} ms for nothing")).is_err());
    }

    #[test]
    fn the_last_word_wins() {
        let d = Temp::new("order");
        let mut s = Store::new(d.0 .0.clone());
        // (The first is still on its way when the second is written.)
        s.count += 1;
        s.write_now("gaga 1\nmood 2\n".into());
        s.put(1, "gaga 1\nmood 1\n");
        assert_eq!(mood(&d.0).as_deref(), Some("2"));
        s.write("gaga 1\nmood 3\n".into());
        s.write_now("gaga 1\nmood 4\n".into());
        assert_eq!(mood(&d.0).as_deref(), Some("4"));
        s.write("gaga 1\nmood 5\n".into());
        s.settle(Duration::from_secs(20));
        assert_eq!(mood(&d.0).as_deref(), Some("5"));
        // The disk is still at it: people do not wait for ever.
        let busy = s.folder.lock().unwrap();
        s.settle(Duration::from_millis(50));
        drop(busy);
    }
}
