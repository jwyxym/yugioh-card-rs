//! Shared card model and PNG renderer for native Rust and WebAssembly.
mod card;
mod render;
mod scene;
mod typography;

pub use card::{Card, CardData, CardKind};

#[cfg(target_arch = "wasm32")]
mod wasm;
