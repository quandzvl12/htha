//! Graphics abstraction shared by the game and platform renderers.
//!
//! Gameplay emits renderer-neutral frame commands. The current Macroquad
//! adapter keeps the migration scaffold runnable while the WGPU surface and
//! device lifecycle are introduced for Android (Vulkan) and iOS (Metal).

pub mod backend;
pub mod frame;
pub mod macroquad_compat;

pub use frame::{DrawCommand, Frame, FrameBuilder, Rgba, TextAlign};
