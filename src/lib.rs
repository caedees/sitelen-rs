//! sitelen — a tiny iced-style TUI framework.
//!
//! Apps implement `Sandbox` (or `Application` for commands/subscriptions),
//! describe their UI as an `Element<Message>` tree, and react to messages.
//!
//! The `column!` / `row!` macros must be imported explicitly
//! (`use sitelen::{column, row};`), because the standard prelude already
//! defines a built-in `column!` macro.

#![doc = include_str!("../README.md")]

pub mod buffer;
pub mod layout;
pub mod palette;
mod runtime;
pub mod terminal;
pub mod widget;

pub use buffer::{Border, Buffer, Style};
pub use layout::{Area, Interactives};
pub use palette::{AMBER, BLUE, CREAM, Color, DIM, FAINT, GOLD, GREEN, MAGENTA, RED, TEAL, lerp};
pub use runtime::{Command, Subscription, run_application};
pub use widget::{Align, Element, Length, button, container, input, rule, spacer, text};

pub mod prelude {
    pub use crate::palette::*;
    pub use crate::widget::{Align, Element, Length, button, container, input, rule, spacer, text};
    pub use crate::{
        Application, Border, Command, Sandbox, Style, Subscription, run, run_application,
    };
}

pub trait Sandbox: Sized {
    type Message: Send + 'static;
    fn new() -> Self;
    fn title(&self) -> String {
        String::new()
    }
    fn update(&mut self, message: Self::Message);
    fn view(&self) -> Element<Self::Message>;
}

pub trait Application: Sized {
    type Message: Send + 'static;
    fn new() -> (Self, Command<Self::Message>);
    fn title(&self) -> String {
        String::new()
    }
    fn update(&mut self, message: Self::Message) -> Command<Self::Message>;
    fn view(&self) -> Element<Self::Message>;
    fn subscription(&self) -> Subscription<Self::Message> {
        Subscription::none()
    }
}

struct Adapt<S>(S);
impl<S: Sandbox> Application for Adapt<S> {
    type Message = S::Message;
    fn new() -> (Self, Command<Self::Message>) {
        (Adapt(S::new()), Command::none())
    }
    fn title(&self) -> String {
        self.0.title()
    }
    fn update(&mut self, m: Self::Message) -> Command<Self::Message> {
        self.0.update(m);
        Command::none()
    }
    fn view(&self) -> Element<Self::Message> {
        self.0.view()
    }
}

pub fn run<S: Sandbox>() -> std::io::Result<()> {
    runtime::run::<Adapt<S>>()
}
