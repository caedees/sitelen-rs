# sitelen

A tiny, dependency-free TUI framework for Rust in the spirit of
[iced](https://iced.rs): describe your interface as a declarative widget tree,
react to messages, and let the runtime handle full-screen framed rendering,
flex layout, raw-mode input, commands and subscriptions.

<p align="center">
  <img src="resources/screenshot.png" alt="sitelen — a full-screen framed TUI running the toki pona word game" width="720">
</p>

[![crates.io](https://img.shields.io/crates/v/sitelen-rs.svg)](https://crates.io/crates/sitelen-rs)
[![docs.rs](https://docs.rs/sitelen-rs/badge.svg)](https://docs.rs/sitelen-rs)
[![license](https://img.shields.io/crates/l/sitelen-rs.svg)](#license)

- **No dependencies.** Pure `std`, with platform FFI only for terminal size and raw mode.
- **iced-style architecture.** `Sandbox` / `Application` traits, messages, `Command`, `Subscription`.
- **Declarative widgets.** `column!`, `row!`, `container`, `text`, `button`, `input`, `spacer`, `rule`.
- **Flex layout.** `Length::Fill / Fixed / Shrink`, spacing, alignment, centered containers.
- **Framed full-screen rendering.** Rounded or square borders, per-cell gradients, scroll-free absolute-row output.
- **Owned raw-mode input.** Live buffer with cursor, Backspace/Delete/arrows/Home/End, Enter to submit, single-key hotkeys.
- **Graceful degradation.** Honors `NO_COLOR`, and falls back to a linear transcript when stdout is not a TTY.

## Quick start

Add the crate (the package is `sitelen-rs`; the import path is `sitelen`):

```console
cargo add sitelen-rs
