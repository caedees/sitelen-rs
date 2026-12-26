use std::io::Read;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::Duration;

use crate::Application;
use crate::buffer::Buffer;
use crate::layout::{self, Area, InputView, Interactives};
use crate::terminal;

pub enum Command<M> {
    None,
    Perform(Box<dyn FnOnce() -> M + Send + 'static>),
    Exit,
}
impl<M> Command<M> {
    pub fn none() -> Self {
        Command::None
    }
    pub fn perform(f: impl FnOnce() -> M + Send + 'static) -> Self {
        Command::Perform(Box::new(f))
    }
    pub fn exit() -> Self {
        Command::Exit
    }
}

pub struct Subscription<M>(pub(crate) Vec<(Duration, Arc<dyn Fn() -> M + Send + Sync>)>);
impl<M> Subscription<M> {
    pub fn none() -> Self {
        Subscription(Vec::new())
    }
    pub fn every(d: Duration, f: impl Fn() -> M + Send + Sync + 'static) -> Self {
        Subscription(vec![(d, Arc::new(f))])
    }
}

#[derive(Clone, Copy)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    CtrlC,
    Esc,
    Other,
}

enum Ev<M> {
    Msg(M),
    Line(String),
    Key(Key),
    Eof,
}

#[derive(Default)]
struct InputBuf {
    chars: Vec<char>,
    cursor: usize,
}
impl InputBuf {
    fn insert(&mut self, c: char) {
        self.chars.insert(self.cursor, c);
        self.cursor += 1;
    }
    fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
    }
    fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }
    fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }
    fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.chars.len());
    }
    fn home(&mut self) {
        self.cursor = 0;
    }
    fn end(&mut self) {
        self.cursor = self.chars.len();
    }
    fn take(&mut self) -> String {
        self.cursor = 0;
        self.chars.drain(..).collect()
    }
    fn empty(&self) -> bool {
        self.chars.is_empty()
    }
}

fn read_byte(r: &mut impl Read) -> Option<u8> {
    let mut b = [0u8; 1];
    match r.read(&mut b) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(b[0]),
    }
}

fn read_key(r: &mut impl Read) -> Option<Key> {
    let b = read_byte(r)?;
    match b {
        0x03 => Some(Key::CtrlC),
        b'\r' | b'\n' => Some(Key::Enter),
        0x7f | 0x08 => Some(Key::Backspace),
        0x1b => match read_byte(r) {
            Some(b'[') | Some(b'O') => match read_byte(r) {
                Some(b'C') => Some(Key::Right),
                Some(b'D') => Some(Key::Left),
                Some(b'H') => Some(Key::Home),
                Some(b'F') => Some(Key::End),
                Some(b'3') => {
                    let _ = read_byte(r);
                    Some(Key::Delete)
                }
                _ => Some(Key::Other),
            },
            _ => Some(Key::Esc),
        },
        b if b < 0x80 => {
            let c = b as char;
            if c.is_control() {
                Some(Key::Other)
            } else {
                Some(Key::Char(c))
            }
        }
        b => {
            let len = if b >= 0xF0 {
                4
            } else if b >= 0xE0 {
                3
            } else {
                2
            };
            let mut utf = vec![b];
            for _ in 1..len {
                match read_byte(r) {
                    Some(x) => utf.push(x),
                    None => return Some(Key::Other),
                }
            }
            match String::from_utf8(utf) {
                Ok(s) => s.chars().next().map(Key::Char),
                Err(_) => Some(Key::Other),
            }
        }
    }
}

fn exec<M: Send + 'static>(cmd: Command<M>, tx: &Sender<Ev<M>>, quit: &mut bool) {
    match cmd {
        Command::None => {}
        Command::Exit => *quit = true,
        Command::Perform(f) => {
            let tx = tx.clone();
            thread::spawn(move || {
                let _ = tx.send(Ev::Msg(f()));
            });
        }
    }
}

fn draw<A: Application>(app: &A, input: &InputBuf) -> Interactives<A::Message> {
    let (w, h) = terminal::size();
    let mut buf = Buffer::new(w, h);
    let mut it = Interactives::default();
    let view = InputView {
        chars: &input.chars,
        cursor: input.cursor,
    };
    layout::draw(
        app.view(),
        Area { x: 0, y: 0, w, h },
        &mut buf,
        &mut it,
        &view,
    );
    if terminal::tty() {
        terminal::hide_cursor();
        print!("{}", buf.render());
        if let Some((x, y, _)) = &it.input {
            terminal::goto(y + 1, x + 1);
            terminal::show_cursor();
        }
        terminal::set_title(&app.title());
        terminal::flush();
    } else {
        println!("{}", buf.render_plain());
    }
    it
}

fn dispatch<M>(it: &mut Interactives<M>, line: &str) -> Option<M> {
    let key = line.trim().to_lowercase();
    if let Some(pos) = it.buttons.iter().position(|(k, _)| *k == key) {
        return Some(it.buttons.remove(pos).1);
    }
    if let Some((_, _, f)) = &it.input {
        return Some(f(line.trim().to_string()));
    }
    None
}

pub fn run_application<A: Application>() -> std::io::Result<()> {
    run::<A>()
}

pub fn run<A: Application>() -> std::io::Result<()> {
    terminal::init();
    let _screen = terminal::Screen::enter();
    let _raw = terminal::Raw::enter();
    let keys = _raw.is_some();

    let (mut app, cmd) = A::new();
    let (tx, rx) = mpsc::channel::<Ev<A::Message>>();

    {
        let tx = tx.clone();
        thread::spawn(move || {
            let stdin = std::io::stdin();
            let mut lock = stdin.lock();
            if keys {
                loop {
                    match read_key(&mut lock) {
                        Some(k) => {
                            if tx.send(Ev::Key(k)).is_err() {
                                break;
                            }
                        }
                        None => {
                            let _ = tx.send(Ev::Eof);
                            break;
                        }
                    }
                }
            } else {
                loop {
                    let mut s = String::new();
                    match std::io::stdin().read_line(&mut s) {
                        Ok(0) | Err(_) => {
                            let _ = tx.send(Ev::Eof);
                            break;
                        }
                        Ok(_) => {
                            let line = s.trim_end_matches(['\n', '\r']).to_string();
                            if tx.send(Ev::Line(line)).is_err() {
                                break;
                            }
                        }
                    }
                }
            }
        });
    }
    for (d, f) in app.subscription().0 {
        let tx = tx.clone();
        thread::spawn(move || {
            loop {
                thread::sleep(d);
                if tx.send(Ev::Msg(f())).is_err() {
                    break;
                }
            }
        });
    }

    let mut quit = false;
    exec(cmd, &tx, &mut quit);
    let mut input = InputBuf::default();
    let mut it = draw(&app, &input);

    while !quit {
        let ev = match rx.recv() {
            Ok(e) => e,
            Err(_) => break,
        };
        let mut batch = vec![ev];
        while let Ok(e) = rx.try_recv() {
            batch.push(e);
        }
        for e in batch {
            match e {
                Ev::Eof => {
                    quit = true;
                    break;
                }
                Ev::Line(l) => {
                    if let Some(m) = dispatch(&mut it, &l) {
                        exec(app.update(m), &tx, &mut quit);
                    }
                }
                Ev::Msg(m) => exec(app.update(m), &tx, &mut quit),
                Ev::Key(k) => match k {
                    Key::CtrlC | Key::Esc => {
                        quit = true;
                        break;
                    }
                    Key::Enter => {
                        let line = input.take();
                        if let Some(m) = dispatch(&mut it, &line) {
                            exec(app.update(m), &tx, &mut quit);
                        }
                    }
                    Key::Backspace => input.backspace(),
                    Key::Delete => input.delete(),
                    Key::Left => input.left(),
                    Key::Right => input.right(),
                    Key::Home => input.home(),
                    Key::End => input.end(),
                    Key::Char(c) => {
                        let lower = c.to_lowercase().to_string();
                        let hot = input.empty()
                            && it
                                .buttons
                                .iter()
                                .any(|(k, _)| *k == lower && k.chars().count() == 1);
                        if hot {
                            if let Some(pos) = it.buttons.iter().position(|(k, _)| *k == lower) {
                                exec(app.update(it.buttons.remove(pos).1), &tx, &mut quit);
                            }
                        } else {
                            input.insert(c);
                        }
                    }
                    Key::Other => {}
                },
            }
        }
        if quit {
            break;
        }
        it = draw(&app, &input);
    }
    Ok(())
}
