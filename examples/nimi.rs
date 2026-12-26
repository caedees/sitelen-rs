//! The toki pona word game as a sitelen application.

use sitelen::prelude::*;
use sitelen::{column, row};
use std::time::Duration;

const WORDS: &[(&str, &[&str])] = &[
    ("pona", &["good", "simple", "nice"]),
    ("telo", &["water", "liquid", "drink"]),
    ("suno", &["sun", "light", "shine"]),
    ("toki", &["talk", "speak", "language", "hello"]),
    ("moku", &["food", "eat", "drink"]),
    ("jan", &["person", "people", "human"]),
    ("ilo", &["tool", "machine", "device"]),
    ("soweli", &["animal", "mammal", "dog", "cat"]),
];

#[derive(Clone)]
enum Message {
    Submit(String),
    Hint,
    Skip,
    Quit,
    Again,
    Tick,
}

struct Nimi {
    round: usize,
    hearts: u8,
    score: u32,
    streak: u32,
    feedback: String,
    hint: bool,
    flash: u8,
    over: bool,
}

impl Nimi {
    fn word(&self) -> (&'static str, &'static [&'static str]) {
        WORDS[self.round % WORDS.len()]
    }
    fn answer(&mut self, ok: bool, detail: String) {
        if ok {
            self.score += 10 + 2 * self.streak.min(8);
            self.streak += 1;
            self.feedback = format!("✔ pona! · {}", detail);
            self.round += 1;
            self.hint = false;
        } else {
            self.hearts -= 1;
            self.streak = 0;
            self.flash = 6;
            self.feedback = format!("✘ ike! · answer: {}", detail);
            if self.hearts == 0 {
                self.over = true;
            }
        }
    }
}

impl Application for Nimi {
    type Message = Message;

    fn new() -> (Self, Command<Message>) {
        (
            Nimi {
                round: 0,
                hearts: 3,
                score: 0,
                streak: 0,
                feedback: "o open! translate the word".into(),
                hint: false,
                flash: 0,
                over: false,
            },
            Command::none(),
        )
    }
    fn title(&self) -> String {
        "musi nimi".into()
    }
    fn subscription(&self) -> Subscription<Message> {
        Subscription::every(Duration::from_millis(120), || Message::Tick)
    }
    fn update(&mut self, m: Message) -> Command<Message> {
        match m {
            Message::Tick => {
                self.flash = self.flash.saturating_sub(1);
            }
            Message::Quit => return Command::exit(),
            Message::Again => {
                *self = Nimi::new().0;
            }
            Message::Hint => {
                self.hint = true;
                self.feedback = format!(
                    "hint: starts with \"{}\"",
                    self.word().0.chars().next().unwrap()
                );
            }
            Message::Skip => {
                let (tp, en) = self.word();
                self.answer(false, format!("{} = {}", tp, en.join(", ")));
            }
            Message::Submit(s) => {
                if self.over {
                    return match s.to_lowercase().as_str() {
                        "" | "y" | "sin" => {
                            *self = Nimi::new().0;
                            Command::none()
                        }
                        _ => Command::exit(),
                    };
                }
                let (tp, en) = self.word();
                let ok = en.iter().any(|g| *g == s.to_lowercase());
                self.answer(ok, format!("{} = {}", tp, en.join(", ")));
            }
        }
        Command::none()
    }
    fn view(&self) -> Element<Message> {
        let hearts = (0..3)
            .map(|i| {
                if (i as u8) < self.hearts {
                    "♥"
                } else {
                    "♡"
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let heart_color = if self.flash > 0 && self.flash % 2 == 0 {
            CREAM
        } else {
            RED
        };

        let body: Element<Message> = if self.over {
            column![
                spacer(Length::Fill),
                text("pini!").bold().color(RED).center(),
                text(format!("score {} · {} rounds", self.score, self.round))
                    .color(GOLD)
                    .center(),
                text("o musi sin?").color(CREAM).center(),
                row![
                    button("[y] sin", Message::Again).key("y").color(GREEN),
                    button("[n] weka", Message::Quit).key("n").color(FAINT),
                ]
                .spacing(4)
                .height(1),
                spacer(Length::Fill),
                input("o musi sin?", Message::Submit),
            ]
            .spacing(1)
            .into()
        } else {
            let (tp, en) = self.word();
            column![
                row![
                    text(hearts).color(heart_color).bold(),
                    spacer(Length::Fill),
                    text(format!("round {} · pu", self.round + 1)).color(DIM),
                ]
                .height(1),
                row![
                    text(format!("score {}", self.score)).color(GOLD),
                    text(format!("streak ×{}", self.streak)).color(TEAL),
                ]
                .spacing(3)
                .height(1),
                rule(GOLD, TEAL),
                text(self.feedback.clone()).color(CREAM),
                spacer(Length::Fill),
                text("toki pona → english").color(BLUE).center(),
                text(tp).bold().color(GOLD).center(),
                text(format!(
                    "( {} )",
                    if self.hint {
                        en[0]
                    } else {
                        "type an english meaning"
                    }
                ))
                .color(DIM)
                .center(),
                spacer(Length::Fill),
                row![
                    button("!hint ½ pts", Message::Hint).color(FAINT),
                    button("!skip −♥", Message::Skip).color(FAINT),
                    button("!quit", Message::Quit).color(FAINT),
                ]
                .spacing(3)
                .height(1),
                input("nimi", Message::Submit),
            ]
            .spacing(1)
            .into()
        };

        container(body)
            .border(Border::rounded().gradient(GOLD, TEAL))
            .padding(2)
            .title("musi nimi")
            .into()
    }
}

fn main() -> std::io::Result<()> {
    sitelen::run_application::<Nimi>()
}
