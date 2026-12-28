//! Starting with the computer: one value in the registry of the person who wants that, and nothing anywhere else.
use std::path::Path;

/// What Windows is to run. The quotes are for blanks in the path.
pub fn command(exe: &str) -> String {
    format!("\"{exe}\"")
}

/// Task Manager has its own switch for such programs and leaves the value itself alone. Its note begins with an odd
/// number when it is off.
pub fn allowed(note: Option<&[u8]>) -> bool {
    note.and_then(|n| n.first()).is_none_or(|b| b & 1 == 0)
}

/// Started right out of a zip file, a program lives in a folder that is swept away sooner or later.
pub fn fleeting(exe: &Path, temp: &Path) -> bool {
    let low = |p: &Path| p.to_string_lossy().to_lowercase();
    let mut t = low(temp);
    if !t.ends_with('\\') {
        t.push('\\');
    }
    low(exe).starts_with(&t)
}

#[cfg(windows)]
pub use registry::*;

#[cfg(windows)]
mod registry {
    use super::*;
    use crate::wide;
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::PathBuf;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLongPathNameW};
    use windows_sys::Win32::System::Registry::*;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NOTES: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const NAME: &str = "GAGA";

    fn read(key: &str, kind: u32) -> Option<Vec<u8>> {
        let (key, name) = (wide(key), wide(NAME));
        let mut out = vec![0u8; 2048];
        let mut n = out.len() as u32;
        let ok = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), kind, null_mut(), out.as_mut_ptr() as _, &mut n) };
        out.truncate(n as usize);
        (ok == ERROR_SUCCESS).then_some(out)
    }
    fn write(what: &str) -> bool {
        let (key, name, v) = (wide(RUN), wide(NAME), wide(what));
        unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), REG_SZ, v.as_ptr() as _, (v.len() * 2) as u32) == ERROR_SUCCESS }
    }
    fn delete(key: &str) {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, wide(key).as_ptr(), wide(NAME).as_ptr()) };
    }
    fn ours() -> Option<String> {
        Some(command(std::env::current_exe().ok()?.to_str()?))
    }

    /// Will it start with the computer?
    pub fn is_on() -> bool {
        read(RUN, RRF_RT_REG_SZ).is_some() && allowed(read(NOTES, RRF_RT_REG_BINARY).as_deref())
    }
    /// The program may have moved since that was wished: notes its new place. One that runs from a stick or out of the
    /// network has not moved: it is only visiting.
    pub fn follow() {
        let Some(is) = read(RUN, RRF_RT_REG_SZ) else { return };
        let is: Vec<u16> = is.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|c| *c != 0).collect();
        if let Some(want) = ours().filter(|w| !w.encode_utf16().eq(is.iter().copied()) && at_home() && !in_a_zip()) {
            write(&want);
        }
    }
    /// False: it could not be done.
    pub fn set(on: bool) -> bool {
        if !on {
            delete(RUN);
            return true;
        }
        if !allowed(read(NOTES, RRF_RT_REG_BINARY).as_deref()) {
            // Switched off in Task Manager once, and now on here by the same person: the newer word counts.
            delete(NOTES);
        }
        ours().is_some_and(|c| write(&c))
    }
    /// On a disk that belongs to this computer.
    fn at_home() -> bool {
        const FIXED: u32 = 3;
        let exe = std::env::current_exe().unwrap_or_default();
        exe.ancestors().last().and_then(Path::to_str).is_some_and(|root| unsafe { GetDriveTypeW(wide(root).as_ptr()) } == FIXED)
    }
    /// Would it be gone the next time?
    pub fn in_a_zip() -> bool {
        fleeting(&whole(std::env::current_exe().unwrap_or_default()), &whole(std::env::temp_dir()))
    }
    /// For people with long names Windows tells some places in short, like C:\Users\LONGNA~1\... This is all of it.
    fn whole(p: PathBuf) -> PathBuf {
        let short: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
        let mut long = vec![0u16; 4096];
        let n = unsafe { GetLongPathNameW(short.as_ptr(), long.as_mut_ptr(), long.len() as u32) } as usize;
        if (1..long.len()).contains(&n) { OsString::from_wide(&long[..n]).into() } else { p }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanks_in_the_path_are_no_trouble() {
        assert_eq!(command(r"D:\my things\GAGA.exe"), "\"D:\\my things\\GAGA.exe\"");
    }

    #[test]
    fn task_manager_has_the_last_word() {
        assert!(allowed(None) && allowed(Some(&[])));
        assert!(allowed(Some(&[2, 0, 0, 0])) && allowed(Some(&[6, 0])));
        assert!(!allowed(Some(&[3, 0, 0, 0, 9])) && !allowed(Some(&[7])));
    }

    #[test]
    fn out_of_a_zip() {
        let t = Path::new(r"C:\Users\duck\AppData\Local\Temp");
        assert!(fleeting(Path::new(r"C:\Users\Duck\AppData\Local\temp\Temp1_GAGA.zip\GAGA\GAGA.exe"), t));
        assert!(!fleeting(Path::new(r"C:\Users\duck\Desktop\GAGA.exe"), t));
        assert!(!fleeting(Path::new(r"C:\Users\duck\AppData\Local\Temperature\GAGA.exe"), t));
        assert!(fleeting(Path::new(r"C:\T\x\GAGA.exe"), Path::new(r"C:\T\")));
    }
}
