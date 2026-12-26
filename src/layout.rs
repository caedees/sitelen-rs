use crate::buffer::{Buffer, Style};
use crate::palette::{CREAM, TEAL, lerp};
use crate::widget::*;

#[derive(Clone, Copy)]
pub struct Area {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub struct InputView<'a> {
    pub chars: &'a [char],
    pub cursor: usize,
}

pub struct Interactives<M> {
    pub buttons: Vec<(String, M)>,
    pub input: Option<(usize, usize, Box<dyn Fn(String) -> M>)>,
}
impl<M> Default for Interactives<M> {
    fn default() -> Self {
        Interactives {
            buttons: Vec::new(),
            input: None,
        }
    }
}

fn resolve(l: Length, avail: usize, nat: usize) -> usize {
    match l {
        Length::Fill => avail,
        Length::Fixed(n) => (n as usize).min(avail),
        Length::Shrink => nat.min(avail),
    }
}
fn offset(a: Align, avail: usize, nat: usize) -> usize {
    match a {
        Align::Start => 0,
        Align::Center => avail.saturating_sub(nat) / 2,
        Align::End => avail.saturating_sub(nat),
    }
}
fn distribute(total: usize, spacing: usize, items: &[(Length, usize)]) -> Vec<usize> {
    let gaps = spacing * items.len().saturating_sub(1);
    let fixed: usize = items
        .iter()
        .map(|(l, n)| match l {
            Length::Fill => 0,
            _ => resolve(*l, total, *n),
        })
        .sum();
    let fills = items
        .iter()
        .filter(|(l, _)| matches!(l, Length::Fill))
        .count();
    let left = total.saturating_sub(fixed + gaps);
    let (base, rem) = if fills > 0 {
        (left / fills, left % fills)
    } else {
        (0, 0)
    };
    let mut seen = 0;
    items
        .iter()
        .map(|(l, n)| match l {
            Length::Fill => {
                let e = if seen < rem { 1 } else { 0 };
                seen += 1;
                base + e
            }
            _ => resolve(*l, total, *n),
        })
        .collect()
}

fn container_pad<M>(c: &Container<M>) -> usize {
    2 * c.padding as usize + if c.border.is_some() { 2 } else { 0 }
}
fn container_nat_w<M>(c: &Container<M>) -> usize {
    nat_w(&c.child) + container_pad(c)
}
fn container_nat_h<M>(c: &Container<M>) -> usize {
    nat_h(&c.child) + container_pad(c)
}
fn column_nat_w<M>(c: &Column<M>) -> usize {
    c.children.iter().map(nat_w).max().unwrap_or(0)
}
fn column_nat_h<M>(c: &Column<M>) -> usize {
    c.children.iter().map(nat_h).sum::<usize>()
        + c.spacing as usize * c.children.len().saturating_sub(1)
}
fn row_nat_w<M>(r: &Row<M>) -> usize {
    r.children.iter().map(nat_w).sum::<usize>()
        + r.spacing as usize * r.children.len().saturating_sub(1)
}
fn row_nat_h<M>(r: &Row<M>) -> usize {
    r.children.iter().map(nat_h).max().unwrap_or(0)
}

fn nat_w<M>(e: &Element<M>) -> usize {
    match e {
        Element::Text(t) => t.content.chars().count(),
        Element::Button(b) => b.label.chars().count(),
        Element::Input(_) => 20,
        Element::Spacer(Length::Fixed(n)) => *n as usize,
        Element::Spacer(_) | Element::Rule(_, _) => 0,
        Element::Column(c) => column_nat_w(c),
        Element::Row(r) => row_nat_w(r),
        Element::Container(c) => container_nat_w(c),
    }
}
fn nat_h<M>(e: &Element<M>) -> usize {
    match e {
        Element::Text(_) | Element::Button(_) | Element::Rule(_, _) => 1,
        Element::Spacer(Length::Fixed(n)) => *n as usize,
        Element::Spacer(_) => 0,
        Element::Input(_) => 3,
        Element::Column(c) => column_nat_h(c),
        Element::Row(r) => row_nat_h(r),
        Element::Container(c) => container_nat_h(c),
    }
}
fn w_len<M>(e: &Element<M>) -> Length {
    match e {
        Element::Text(t) => t.width,
        Element::Column(c) => c.width,
        Element::Row(r) => r.width,
        Element::Container(c) => c.width,
        Element::Input(i) => i.width,
        Element::Spacer(l) => *l,
        Element::Button(_) => Length::Shrink,
        Element::Rule(_, _) => Length::Fill,
    }
}
fn h_len<M>(e: &Element<M>) -> Length {
    match e {
        Element::Column(c) => c.height,
        Element::Row(r) => r.height,
        Element::Container(c) => c.height,
        Element::Spacer(l) => *l,
        _ => Length::Fixed(nat_h(e) as u16),
    }
}

pub fn draw<M>(
    el: Element<M>,
    a: Area,
    buf: &mut Buffer,
    it: &mut Interactives<M>,
    inp: &InputView,
) {
    if a.w == 0 || a.h == 0 {
        return;
    }
    match el {
        Element::Text(t) => {
            let n = t.content.chars().count();
            let x = a.x + offset(t.align, a.w, n);
            let y = a.y + a.h.saturating_sub(1) / 2;
            buf.text(x, y, &t.content, t.st);
        }
        Element::Spacer(_) => {}
        Element::Rule(ca, cb) => {
            let y = a.y + a.h.saturating_sub(1) / 2;
            for i in 0..a.w {
                let t = i as f32 / (a.w - 1).max(1) as f32;
                buf.put(a.x + i, y, '─', Style::default().color(lerp(ca, cb, t)));
            }
        }
        Element::Button(b) => {
            let n = b.label.chars().count();
            let x = a.x + offset(Align::Center, a.w, n);
            let y = a.y + a.h.saturating_sub(1) / 2;
            buf.text(x, y, &b.label, b.st);
            it.buttons.push((b.key.to_lowercase(), b.message));
        }
        Element::Input(i) => {
            if a.h >= 3 {
                let b = crate::buffer::Border::rounded().color(TEAL);
                buf.frame(a.x, a.y, a.w, a.h, &b, Some(i.title.as_str()));
                buf.put(a.x + 2, a.y + 1, '›', Style::default().color(TEAL).bold());
                let interior = a.w.saturating_sub(5);
                let cur = inp.cursor.min(inp.chars.len());
                let off = cur.saturating_sub(interior.saturating_sub(1));
                let st = Style::default().color(CREAM);
                for (k, ch) in inp.chars.iter().skip(off).take(interior).enumerate() {
                    buf.put(a.x + 4 + k, a.y + 1, *ch, st);
                }
                if it.input.is_none() {
                    it.input = Some((a.x + 4 + (cur - off), a.y + 1, i.on_submit));
                }
            }
        }
        Element::Container(c) => {
            let w = resolve(c.width, a.w, container_nat_w(&c));
            let h = resolve(c.height, a.h, container_nat_h(&c));
            if let Some(b) = &c.border {
                buf.frame(a.x, a.y, w, h, b, c.title.as_deref());
            }
            let edge = if c.border.is_some() { 1 } else { 0 } + c.padding as usize;
            let inner = Area {
                x: a.x + edge,
                y: a.y + edge,
                w: w.saturating_sub(2 * edge),
                h: h.saturating_sub(2 * edge),
            };
            let center = c.center;
            let child = *c.child;
            if center {
                let cw = nat_w(&child).min(inner.w);
                let ch = nat_h(&child).min(inner.h);
                let ca = Area {
                    x: inner.x + offset(Align::Center, inner.w, cw),
                    y: inner.y + offset(Align::Center, inner.h, ch),
                    w: cw,
                    h: ch,
                };
                draw(child, ca, buf, it, inp);
            } else {
                draw(child, inner, buf, it, inp);
            }
        }
        Element::Column(c) => {
            let w = resolve(c.width, a.w, column_nat_w(&c));
            let h = resolve(c.height, a.h, column_nat_h(&c));
            let items: Vec<(Length, usize)> =
                c.children.iter().map(|e| (h_len(e), nat_h(e))).collect();
            let sizes = distribute(h, c.spacing as usize, &items);
            let (spacing, align) = (c.spacing as usize, c.align);
            let mut y = a.y;
            for (child, ch) in c.children.into_iter().zip(sizes) {
                let cw = resolve(w_len(&child), w, nat_w(&child));
                let x = a.x + offset(align, w, cw);
                draw(child, Area { x, y, w: cw, h: ch }, buf, it, inp);
                y += ch + spacing;
            }
        }
        Element::Row(r) => {
            let w = resolve(r.width, a.w, row_nat_w(&r));
            let h = resolve(r.height, a.h, row_nat_h(&r));
            let items: Vec<(Length, usize)> =
                r.children.iter().map(|e| (w_len(e), nat_w(e))).collect();
            let sizes = distribute(w, r.spacing as usize, &items);
            let spacing = r.spacing as usize;
            let mut x = a.x;
            for (child, cw) in r.children.into_iter().zip(sizes) {
                let ch = resolve(h_len(&child), h, nat_h(&child));
                let y = a.y + offset(Align::Center, h, ch);
                draw(child, Area { x, y, w: cw, h: ch }, buf, it, inp);
                x += cw + spacing;
            }
        }
    }
}
