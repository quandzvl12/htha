//! Deterministic time-based sprite animation.

#[derive(Clone, Debug, PartialEq)]
pub struct FrameAnimation {
    frame_count: u32,
    frame_duration: f32,
    elapsed: f32,
    looping: bool,
}

impl FrameAnimation {
    pub fn new(frame_count: u32, frame_duration: f32, looping: bool) -> Result<Self, String> {
        if frame_count == 0 {
            return Err("Sprite animation must contain at least one frame".to_owned());
        }
        if !frame_duration.is_finite() || frame_duration <= 0.0 {
            return Err("Sprite animation frame duration must be finite and positive".to_owned());
        }

        Ok(Self {
            frame_count,
            frame_duration,
            elapsed: 0.0,
            looping,
        })
    }

    pub fn update(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }

        let duration = self.frame_count as f32 * self.frame_duration;
        let next_elapsed = self.elapsed + dt;
        if self.looping {
            self.elapsed = next_elapsed % duration;
        } else {
            self.elapsed = next_elapsed.min(duration);
        }
    }

    pub fn current_frame(&self) -> u32 {
        ((self.elapsed / self.frame_duration).floor() as u32).min(self.frame_count - 1)
    }

    pub fn is_finished(&self) -> bool {
        !self.looping && self.elapsed >= self.frame_count as f32 * self.frame_duration
    }

    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_advances_at_the_requested_frame_rate() {
        let mut animation = FrameAnimation::new(4, 0.1, true).unwrap();
        animation.update(0.21);
        assert_eq!(animation.current_frame(), 2);
    }

    #[test]
    fn looping_animation_wraps_after_the_last_frame() {
        let mut animation = FrameAnimation::new(4, 0.1, true).unwrap();
        animation.update(0.45);
        assert_eq!(animation.current_frame(), 0);
    }

    #[test]
    fn non_looping_animation_holds_last_frame_and_reports_completion() {
        let mut animation = FrameAnimation::new(3, 0.1, false).unwrap();
        animation.update(1.0);
        assert_eq!(animation.current_frame(), 2);
        assert!(animation.is_finished());
    }

    #[test]
    fn invalid_delta_is_ignored_and_reset_rewinds_animation() {
        let mut animation = FrameAnimation::new(2, 0.2, true).unwrap();
        animation.update(f32::NAN);
        animation.update(0.25);
        assert_eq!(animation.current_frame(), 1);
        animation.reset();
        assert_eq!(animation.current_frame(), 0);
    }
}
