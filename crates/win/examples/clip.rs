//! Looks at what lies on the clipboard, after 「复制成图片」. For tools/wine.sh and for a real Windows:
//!
//!   clip [DIR]      names every format that lies there; saves the pictures as DIR/clip.png and DIR/clip.bmp
//!   clip hold       keeps the clipboard to itself for ten seconds, as some programs do: what does GAGA say to that?
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use std::ptr::null_mut;
    use windows_sys::Win32::System::DataExchange::*;
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
    use windows_sys::Win32::System::Ole::{CF_DIB, CF_DIBV5};

    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    unsafe {
        assert!(OpenClipboard(null_mut()) != 0, "somebody else has it open");
        if dir == "hold" {
            return std::thread::sleep(std::time::Duration::from_secs(10));
        }
        let mut format = 0;
        loop {
            format = EnumClipboardFormats(format);
            if format == 0 {
                break;
            }
            let mut letters = [0u16; 64];
            let n = GetClipboardFormatNameW(format, letters.as_mut_ptr(), 64).max(0) as usize;
            let name = match format as u16 {
                CF_DIB => "CF_DIB".to_string(),
                CF_DIBV5 => "CF_DIBV5".to_string(),
                2 => "CF_BITMAP".to_string(),
                _ => String::from_utf16_lossy(&letters[..n]),
            };
            // A CF_BITMAP is no memory but a handle of the drawing part of Windows.
            let memory = if format == 2 { null_mut() } else { GetClipboardData(format) };
            let at = if memory.is_null() { null_mut() } else { GlobalLock(memory) as *mut u8 };
            let data = if at.is_null() { Vec::new() } else { std::slice::from_raw_parts(at, GlobalSize(memory)).to_vec() };
            println!("{format:5} {name:12} {} bytes", data.len());
            if name == "PNG" {
                std::fs::write(format!("{dir}/clip.png"), &data).expect("cannot save it");
            }
            if name == "CF_DIB" {
                // As a file it has a head of 14 bytes more: its size, and where the pixels begin.
                let mut file = b"BM".to_vec();
                file.extend((data.len() as u32 + 14).to_le_bytes());
                file.extend([0; 4]);
                file.extend((14 + u32::from_le_bytes([data[0], data[1], data[2], data[3]])).to_le_bytes());
                file.extend(&data);
                std::fs::write(format!("{dir}/clip.bmp"), &file).expect("cannot save it");
            }
            if !at.is_null() {
                GlobalUnlock(memory);
            }
        }
        CloseClipboard();
    }
}
