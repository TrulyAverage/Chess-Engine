use godot::prelude::*;

use crate::core;

/// Node exposed to GDScript. Keep it a thin wrapper over `core`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct ChessEngine {
    base: Base<Node>,
}

#[godot_api]
impl INode for ChessEngine {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl ChessEngine {
    /// Returns a string so you can confirm the extension loaded.
    #[func]
    fn hello(&self) -> GString {
        GString::from(&format!("ChessEngine (Rust) v{} loaded", core::engine_version()))
    }
}
