#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn main() {
    htah_adventure::run_desktop();
}
