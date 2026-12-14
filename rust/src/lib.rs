//! Chess engine crate.
//!
//! Layout:
//! - `core/`   pure Rust engine logic, no Godot types. Unit-testable with `cargo test`.
//! - `godot_api.rs`  thin GDExtension wrappers exposing the core to GDScript.

mod core;
mod godot_api;

use godot::prelude::*;

struct ChessEngineExtension;

#[gdextension]
unsafe impl ExtensionLibrary for ChessEngineExtension {}
