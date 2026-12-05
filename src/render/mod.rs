//! WGPU rendering implementation shared by Android (Vulkan) and iOS (Metal).
//!
//! Gameplay produces renderer-neutral frames. The WGPU backend owns GPU
//! resources; atlas, animation and camera calculations are CPU-side modules.

pub mod actors;
pub mod animation;
pub mod atlas;
pub mod backend;
pub mod camera;
pub mod canvas;
pub mod font;
pub mod frame;
pub mod geometry;
pub mod texture;
pub mod viewport;
pub mod wgpu_renderer;

pub use camera::Camera2D;
pub use frame::{Frame, FrameBuilder, Rect, Rgba, TextAlign, UvRect};
pub use viewport::ViewportLayout;
