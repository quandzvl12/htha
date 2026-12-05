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

/// Hide Android status/navigation bars and let the system reveal them only
/// as transient overlays when the user swipes from a screen edge.
pub fn enable_android_immersive_mode(
    vm_ptr: *mut std::ffi::c_void,
    activity_ptr: *mut std::ffi::c_void,
) -> Result<(), String> {
    use jni::{
        objects::{JObject, JValue},
        JavaVM,
    };

    const FLAG_FULLSCREEN: i32 = 0x0000_0400;
    const IMMERSIVE_STICKY_FLAGS: i32 = 0x0000_0100
        | 0x0000_0200
        | 0x0000_0400
        | 0x0000_0002
        | 0x0000_0004
        | 0x0000_1000;

    if vm_ptr.is_null() || activity_ptr.is_null() {
        return Err("Android Java VM or Activity pointer is null".to_owned());
    }
    let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) }
        .map_err(|error| format!("Could not access Android Java VM: {error}"))?;

    vm.attach_current_thread(|env| -> jni::errors::Result<()> {
        // AndroidApp owns this Activity reference. Promote it to a local JNI
        // reference for this call without letting JObject drop the owned handle.
        let activity_raw = activity_ptr as jni::sys::jobject;
        let activity_owner = unsafe { JObject::from_raw(activity_raw) };
        let activity = env.new_local_ref(&activity_owner)?;
        std::mem::forget(activity_owner);

        let window = env
            .call_method(&activity, "getWindow", "()Landroid/view/Window;", &[])?
            .l()?;
        if window.is_null() {
            return Err(jni::errors::Error::NullPtr("Activity.getWindow"));
        }

        env.call_method(
            &window,
            "addFlags",
            "(I)V",
            &[JValue::Int(FLAG_FULLSCREEN)],
        )?;

        let decor_view = env
            .call_method(
                &window,
                "getDecorView",
                "()Landroid/view/View;",
                &[],
            )?
            .l()?;
        if decor_view.is_null() {
            return Err(jni::errors::Error::NullPtr("Window.getDecorView"));
        }

        // Keep immersive-sticky enabled for pre-Android 11 devices as well.
        env.call_method(
            &decor_view,
            "setSystemUiVisibility",
            "(I)V",
            &[JValue::Int(IMMERSIVE_STICKY_FLAGS)],
        )?;

        let sdk = env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?;
        if sdk >= 30 {
            let controller = env
                .call_method(
                    &window,
                    "getInsetsController",
                    "()Landroid/view/WindowInsetsController;",
                    &[],
                )?
                .l()?;
            if !controller.is_null() {
                let status_bars = env
                    .call_static_method(
                        "android/view/WindowInsets$Type",
                        "statusBars",
                        "()I",
                        &[],
                    )?
                    .i()?;
                let navigation_bars = env
                    .call_static_method(
                        "android/view/WindowInsets$Type",
                        "navigationBars",
                        "()I",
                        &[],
                    )?
                    .i()?;
                let behavior = env
                    .get_static_field(
                        "android/view/WindowInsetsController",
                        "BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE",
                        "I",
                    )?
                    .i()?;

                env.call_method(
                    &controller,
                    "setSystemBarsBehavior",
                    "(I)V",
                    &[JValue::Int(behavior)],
                )?;
                env.call_method(
                    &controller,
                    "hide",
                    "(I)V",
                    &[JValue::Int(status_bars | navigation_bars)],
                )?;
            }
        }

        Ok(())
    })
    .map_err(|error| format!("Could not enable Android immersive mode: {error}"))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_is_always_resolved() {
        let _ = current();
    }
}
