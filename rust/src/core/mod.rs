//! Godot-free chess engine core. Put board, move generation, search here.

/// Placeholder so the wiring can be tested end to end.
pub fn engine_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_not_empty() {
        assert!(!engine_version().is_empty());
    }
}
