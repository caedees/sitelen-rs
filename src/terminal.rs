use std::io::{self, IsTerminal, Write};
use std::sync::atomic::{AtomicBool, Ordering};

static TTY: AtomicBool = AtomicBool::new(false);
static COLOR: AtomicBool = AtomicBool::new(true);

pub fn init() {
    enable_vt();
    let t = io::stdout().is_terminal();
    TTY.store(t, Ordering::Relaxed);
    COLOR.store(
        t && std::env::var_os("NO_COLOR").is_none(),
        Ordering::Relaxed,
    );
}

pub fn tty() -> bool {
    TTY.load(Ordering::Relaxed)
}
pub(crate) fn color_on() -> bool {
    COLOR.load(Ordering::Relaxed)
}

pub fn size() -> (usize, usize) {
    if let Some(s) = size_raw() {
        return s;
    }
    let c = std::env::var("COLUMNS").ok().and_then(|v| v.parse().ok());
    let r = std::env::var("LINES").ok().and_then(|v| v.parse().ok());
    (c.unwrap_or(80), r.unwrap_or(24))
}

#[cfg(unix)]
fn size_raw() -> Option<(usize, usize)> {
    use std::os::raw::{c_int, c_ulong};
    #[repr(C)]
    struct Winsize {
        row: u16,
        col: u16,
        x: u16,
        y: u16,
    }
    unsafe extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    const TIOCGWINSZ: c_ulong = 0x5413;
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    const TIOCGWINSZ: c_ulong = 0x4008_7468;
    unsafe {
        let mut ws = Winsize {
            row: 0,
            col: 0,
            x: 0,
            y: 0,
        };
        if ioctl(1, TIOCGWINSZ, &mut ws) == 0 && ws.col > 0 && ws.row > 0 {
            Some((ws.col as usize, ws.row as usize))
        } else {
            None
        }
    }
}

#[cfg(windows)]
fn size_raw() -> Option<(usize, usize)> {
    #[repr(C)]
    struct Coord {
        x: i16,
        y: i16,
    }
    #[repr(C)]
    struct Rect {
        l: i16,
        t: i16,
        r: i16,
        b: i16,
    }
    #[repr(C)]
    struct Info {
        size: Coord,
        cursor: Coord,
        attrs: u16,
        win: Rect,
        max: Coord,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(h: u32) -> isize;
        fn GetConsoleScreenBufferInfo(h: isize, info: *mut Info) -> i32;
    }
    unsafe {
        let h = GetStdHandle((-11i32) as u32);
        let mut info: Info = std::mem::zeroed();
        if GetConsoleScreenBufferInfo(h, &mut info) != 0 {
            let c = (info.win.r - info.win.l + 1) as usize;
            let r = (info.win.b - info.win.t + 1) as usize;
            if c > 0 && r > 0 {
                return Some((c, r));
            }
        }
        None
    }
}

#[cfg(not(any(unix, windows)))]
fn size_raw() -> Option<(usize, usize)> {
    None
}

pub struct Screen;
impl Screen {
    pub fn enter() -> Self {
        if tty() {
            print!("\x1b[?1049h\x1b[2J\x1b[H\x1b[?25l");
            let _ = io::stdout().flush();
        }
        Screen
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        if tty() {
            print!("\x1b[?25h\x1b[?1049l");
            let _ = io::stdout().flush();
        }
    }
}

pub struct Raw;
impl Raw {
    pub fn enter() -> Option<Raw> {
        if tty() && raw::enter() {
            Some(Raw)
        } else {
            None
        }
    }
}
impl Drop for Raw {
    fn drop(&mut self) {
        raw::leave();
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod raw {
    use std::os::raw::c_int;
    use std::sync::Mutex;

    #[cfg(target_os = "linux")]
    type Flag = u32;
    #[cfg(target_os = "macos")]
    type Flag = u64;

    #[cfg(target_os = "linux")]
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Termios {
        iflag: Flag,
        oflag: Flag,
        cflag: Flag,
        lflag: Flag,
        line: u8,
        cc: [u8; 32],
        ispeed: Flag,
        ospeed: Flag,
    }
    #[cfg(target_os = "macos")]
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Termios {
        iflag: Flag,
        oflag: Flag,
        cflag: Flag,
        lflag: Flag,
        line: u8,
        cc: [u8; 20],
        ispeed: Flag,
        ospeed: Flag,
    }

    unsafe extern "C" {
        fn tcgetattr(fd: c_int, t: *mut Termios) -> c_int;
        fn tcsetattr(fd: c_int, act: c_int, t: *const Termios) -> c_int;
    }

    #[cfg(target_os = "linux")]
    const ICANON: Flag = 0x2;
    #[cfg(target_os = "linux")]
    const ECHO: Flag = 0x8;
    #[cfg(target_os = "linux")]
    const VMIN: usize = 6;
    #[cfg(target_os = "linux")]
    const VTIME: usize = 5;

    #[cfg(target_os = "macos")]
    const ICANON: Flag = 0x100;
    #[cfg(target_os = "macos")]
    const ECHO: Flag = 0x8;
    #[cfg(target_os = "macos")]
    const VMIN: usize = 16;
    #[cfg(target_os = "macos")]
    const VTIME: usize = 17;

    static SAVED: Mutex<Option<Termios>> = Mutex::new(None);

    pub fn enter() -> bool {
        unsafe {
            let mut t: Termios = std::mem::zeroed();
            if tcgetattr(0, &mut t) != 0 {
                return false;
            }
            *SAVED.lock().unwrap() = Some(t);
            t.lflag &= !(ICANON | ECHO);
            t.cc[VMIN] = 1;
            t.cc[VTIME] = 1;
            tcsetattr(0, 0, &t) == 0
        }
    }
    pub fn leave() {
        if let Some(t) = *SAVED.lock().unwrap() {
            unsafe {
                tcsetattr(0, 0, &t);
            }
        }
    }
}

#[cfg(windows)]
mod raw {
    use std::sync::Mutex;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(h: u32) -> isize;
        fn GetConsoleMode(h: isize, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: isize, mode: u32) -> i32;
    }
    static SAVED: Mutex<Option<u32>> = Mutex::new(None);
    pub fn enter() -> bool {
        unsafe {
            let h = GetStdHandle((-10i32) as u32);
            let mut mode = 0u32;
            if GetConsoleMode(h, &mut mode) == 0 {
                return false;
            }
            *SAVED.lock().unwrap() = Some(mode);
            SetConsoleMode(h, (mode & !(0x0002 | 0x0004)) | 0x0200) != 0
        }
    }
    pub fn leave() {
        if let Some(m) = *SAVED.lock().unwrap() {
            unsafe {
                let h = GetStdHandle((-10i32) as u32);
                SetConsoleMode(h, m);
            }
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod raw {
    pub fn enter() -> bool {
        false
    }
    pub fn leave() {}
}

pub fn goto(row: usize, col: usize) {
    if tty() {
        print!("\x1b[{};{}H", row, col);
    }
}
pub fn hide_cursor() {
    if tty() {
        print!("\x1b[?25l");
    }
}
pub fn show_cursor() {
    if tty() {
        print!("\x1b[?25h");
    }
}
pub fn set_title(t: &str) {
    if tty() {
        print!("\x1b]0;{}\x07", t);
    }
}
pub fn flush() {
    let _ = io::stdout().flush();
}

#[cfg(windows)]
fn enable_vt() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(h: u32) -> isize;
        fn GetConsoleMode(h: isize, mode: *mut u32) -> i32;
        fn SetConsoleMode(h: isize, mode: u32) -> i32;
    }
    unsafe {
        let h = GetStdHandle((-11i32) as u32);
        let mut mode = 0u32;
        if GetConsoleMode(h, &mut mode) != 0 {
            SetConsoleMode(h, mode | 0x0004);
        }
    }
}
#[cfg(not(windows))]
fn enable_vt() {}
