use crate::palette::{Color, lerp};
use crate::terminal;

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Style {
    pub fg: Option<Color>,
    pub bold: bool,
}
impl Style {
    pub fn color(mut self, c: Color) -> Self {
        self.fg = Some(c);
        self
    }
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
}

#[derive(Clone, Copy)]
pub struct Border {
    pub rounded: bool,
    pub st: Style,
    pub grad: Option<(Color, Color)>,
}
impl Border {
    pub fn rounded() -> Self {
        Border {
            rounded: true,
            st: Style::default(),
            grad: None,
        }
    }
    pub fn square() -> Self {
        Border {
            rounded: false,
            st: Style::default(),
            grad: None,
        }
    }
    pub fn color(mut self, c: Color) -> Self {
        self.st.fg = Some(c);
        self.grad = None;
        self
    }
    pub fn gradient(mut self, a: Color, b: Color) -> Self {
        self.grad = Some((a, b));
        self
    }
    fn at(&self, t: f32) -> Style {
        match self.grad {
            Some((a, b)) => Style {
                fg: Some(lerp(a, b, t)),
                bold: false,
            },
            None => self.st,
        }
    }
}

#[derive(Clone, Copy)]
struct Cell {
    ch: char,
    st: Style,
}

pub struct Buffer {
    pub w: usize,
    pub h: usize,
    cells: Vec<Cell>,
}

impl Buffer {
    pub fn new(w: usize, h: usize) -> Self {
        Buffer {
            w,
            h,
            cells: vec![
                Cell {
                    ch: ' ',
                    st: Style::default()
                };
                w * h
            ],
        }
    }
    pub fn put(&mut self, x: usize, y: usize, ch: char, st: Style) {
        if x < self.w && y < self.h {
            self.cells[y * self.w + x] = Cell { ch, st };
        }
    }
    pub fn text(&mut self, x: usize, y: usize, s: &str, st: Style) {
        for (i, c) in s.chars().enumerate() {
            self.put(x + i, y, c, st);
        }
    }
    pub fn hline(&mut self, x: usize, y: usize, len: usize, ch: char, st: Style) {
        for i in 0..len {
            self.put(x + i, y, ch, st);
        }
    }
    pub fn frame(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        b: &Border,
        title: Option<&str>,
    ) {
        if w < 2 || h < 2 {
            return;
        }
        let (tl, tr, bl, br) = if b.rounded {
            ('╭', '╮', '╰', '╯')
        } else {
            ('┌', '┐', '└', '┘')
        };
        let dx = (w - 1).max(1) as f32;
        let dy = (h - 1).max(1) as f32;
        for i in 0..w {
            let t = i as f32 / dx;
            self.put(x + i, y, '─', b.at(t));
            self.put(x + i, y + h - 1, '─', b.at(t));
        }
        for j in 0..h {
            let t = j as f32 / dy;
            self.put(x, y + j, '│', b.at(t));
            self.put(x + w - 1, y + j, '│', b.at(t));
        }
        self.put(x, y, tl, b.at(0.0));
        self.put(x + w - 1, y, tr, b.at(1.0));
        self.put(x, y + h - 1, bl, b.at(0.5));
        self.put(x + w - 1, y + h - 1, br, b.at(1.0));
        if let Some(t) = title {
            self.put(x + 1, y, '─', b.at(0.0));
            let st = Style {
                bold: true,
                ..b.at(0.15)
            };
            self.text(x + 2, y, &format!(" {} ", t), st);
        }
    }

    fn push_style(out: &mut String, st: Style) {
        out.push_str("\x1b[0m");
        if terminal::color_on() {
            if let Some(fg) = st.fg {
                out.push_str(&format!(
                    "\x1b[{}38;2;{};{};{}m",
                    if st.bold { "1;" } else { "" },
                    fg.0,
                    fg.1,
                    fg.2
                ));
            } else if st.bold {
                out.push_str("\x1b[1m");
            }
        }
    }

    pub fn render(&self) -> String {
        let mut out = String::from("\x1b[2J");
        for y in 0..self.h {
            out.push_str(&format!("\x1b[{};1H", y + 1));
            let mut cur = Style::default();
            let mut started = false;
            for x in 0..self.w {
                let c = self.cells[y * self.w + x];
                if !started || c.st != cur {
                    Self::push_style(&mut out, c.st);
                    cur = c.st;
                    started = true;
                }
                out.push(c.ch);
            }
            out.push_str("\x1b[0m");
        }
        out
    }

    pub fn render_plain(&self) -> String {
        let mut out = String::new();
        for y in 0..self.h {
            for x in 0..self.w {
                out.push(self.cells[y * self.w + x].ch);
            }
            out.push('\n');
        }
        out
    }
}
