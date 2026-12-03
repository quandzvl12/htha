/// Compile-time platform identity used for platform-specific services.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Android,
    Ios,
    Desktop,
}

pub const fn current() -> Platform {
    #[cfg(target_os = "android")]
    {
        Platform::Android
    }
    #[cfg(target_os = "ios")]
    {
        Platform::Ios
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        Platform::Desktop
    }
}

pub const fn is_mobile() -> bool {
    matches!(current(), Platform::Android | Platform::Ios)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_is_always_resolved() {
        let _ = current();
    }
}
