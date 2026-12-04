//! Explicit WGPU backend policy for the two native mobile targets.

use crate::platform::Platform;

/// The graphics API that WGPU is allowed to use on a platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsBackend {
    Vulkan,
    Metal,
    /// Development-only backend selection for desktop CI and previews.
    DesktopPrimary,
}

impl GraphicsBackend {
    pub const fn for_platform(platform: Platform) -> Self {
        match platform {
            Platform::Android => Self::Vulkan,
            Platform::Ios => Self::Metal,
            Platform::Desktop => Self::DesktopPrimary,
        }
    }

    /// Return only the backends allowed by the platform decision.
    ///
    /// Android is intentionally Vulkan-only and iOS is Metal-only. There is
    /// no silent GLES or cross-API fallback on mobile: unsupported devices
    /// should report a clear initialization error instead of changing APIs.
    pub const fn wgpu_backends(self) -> wgpu::Backends {
        match self {
            Self::Vulkan => wgpu::Backends::VULKAN,
            Self::Metal => wgpu::Backends::METAL,
            Self::DesktopPrimary => wgpu::Backends::PRIMARY,
        }
    }

    /// The concrete adapter backend expected for strict mobile targets.
    /// Desktop preview deliberately accepts any WGPU primary backend.
    pub const fn expected_wgpu_backend(self) -> Option<wgpu::Backend> {
        match self {
            Self::Vulkan => Some(wgpu::Backend::Vulkan),
            Self::Metal => Some(wgpu::Backend::Metal),
            Self::DesktopPrimary => None,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Vulkan => "Vulkan",
            Self::Metal => "Metal",
            Self::DesktopPrimary => "WGPU primary desktop backend",
        }
    }
}

pub const fn current() -> GraphicsBackend {
    GraphicsBackend::for_platform(crate::platform::current())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_is_vulkan_only() {
        let backend = GraphicsBackend::for_platform(Platform::Android);
        assert_eq!(backend, GraphicsBackend::Vulkan);
        assert_eq!(backend.wgpu_backends(), wgpu::Backends::VULKAN);
    }

    #[test]
    fn iphone_is_metal_only() {
        let backend = GraphicsBackend::for_platform(Platform::Ios);
        assert_eq!(backend, GraphicsBackend::Metal);
        assert_eq!(backend.wgpu_backends(), wgpu::Backends::METAL);
    }

    #[test]
    fn strict_mobile_policies_name_the_required_adapter_backend() {
        assert_eq!(
            GraphicsBackend::Vulkan.expected_wgpu_backend(),
            Some(wgpu::Backend::Vulkan)
        );
        assert_eq!(
            GraphicsBackend::Metal.expected_wgpu_backend(),
            Some(wgpu::Backend::Metal)
        );
        assert_eq!(
            GraphicsBackend::DesktopPrimary.expected_wgpu_backend(),
            None
        );
    }

    #[test]
    fn desktop_uses_wgpu_primary_backends_for_ci_preview() {
        let backend = GraphicsBackend::for_platform(Platform::Desktop);
        assert_eq!(backend, GraphicsBackend::DesktopPrimary);
        assert_eq!(backend.wgpu_backends(), wgpu::Backends::PRIMARY);
    }
}
