//! WGPU rendering implementation shared by Android (Vulkan) and iOS (Metal).
//!
//! Game logic emits renderer-neutral frame commands. The native host owns the
//! winit window and WGPU surface lifecycle; this module owns GPU resources.

pub mod backend;
pub mod frame;
pub mod geometry;
pub mod wgpu_renderer;

pub use frame::{DrawCommand, Frame, FrameBuilder, Rgba, TextAlign};
