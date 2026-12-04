// The Android NativeActivity enters through the exported android_main function
// in the cdylib. Cargo still builds this binary target, so keep a no-op main
// to satisfy the Android binary target without starting a second event loop.
#[cfg(target_os = "android")]
fn main() {}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn main() {
    htah_adventure::run_desktop();
}
