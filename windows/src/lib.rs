//! Almighty 24 for Windows. The game logic is the same as in the Android app.

/// Game content such as worlds, eggs and texts.
pub mod content;
/// The pure game rules, with no drawing.
pub mod engine;
/// Reading content packs from JSON.
pub mod pack;
/// Saved player progress.
pub mod progress;
/// Screens, drawing and input handling.
pub mod ui;
/// Checking for new versions.
pub mod update;
/// Bird sounds made in code.
pub mod chirps;
