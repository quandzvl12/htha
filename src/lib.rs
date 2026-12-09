use std::{collections::HashSet, sync::Arc, time::Instant};

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

mod config;
mod game;
mod input;
mod items;
mod platform;
mod render;
mod ui;

use game::Game;
use input::{FrameInput, TouchStick};
use render::{backend, viewport::ViewportLayout, wgpu_renderer::WgpuRenderer};

#[derive(Clone, Copy, Debug)]
struct SkillTouch {
    finger_id: u64,
    start_logical_x: f32,
    last_logical_x: f32,
    dragged: bool,
}

#[derive(Clone, Copy, Debug)]
struct MenuTouch {
    finger_id: u64,
    start_logical_y: f32,
    last_logical_y: f32,
    dragged: bool,
}

impl MenuTouch {
    fn move_to(&mut self, logical_y: f32) -> f32 {
        if !logical_y.is_finite() {
            return 0.0;
        }
        if !self.dragged && (logical_y - self.start_logical_y).abs() < 6.0 {
            self.last_logical_y = logical_y;
            return 0.0;
        }
        self.dragged = true;
        let delta = self.last_logical_y - logical_y;
        self.last_logical_y = logical_y;
        delta
    }
}

#[derive(Default)]
struct NativeApp {
    window: Option<Arc<Window>>,
    renderer: Option<WgpuRenderer>,
    game: Option<Game>,
    pressed_keys: HashSet<KeyCode>,
    pointer_pressed: bool,
    pointer_position: Option<[f32; 2]>,
    skill_pressed: [bool; 15],
    skill_scroll_delta: f32,
    menu_scroll_delta: f32,
    skill_touch: Option<SkillTouch>,
    menu_touch: Option<MenuTouch>,
    touch_stick: TouchStick,
    last_frame: Option<Instant>,
    android_immersive_handles: Option<(usize, usize)>,
}

impl NativeApp {
    fn movement(&self) -> [f32; 2] {
        let touch_movement = self.touch_stick.movement();
        if touch_movement != [0.0, 0.0] {
            return touch_movement;
        }

        let left = self.pressed_keys.contains(&KeyCode::ArrowLeft)
            || self.pressed_keys.contains(&KeyCode::KeyA);
        let right = self.pressed_keys.contains(&KeyCode::ArrowRight)
            || self.pressed_keys.contains(&KeyCode::KeyD);
        let up = self.pressed_keys.contains(&KeyCode::ArrowUp)
            || self.pressed_keys.contains(&KeyCode::KeyW);
        let down = self.pressed_keys.contains(&KeyCode::ArrowDown)
            || self.pressed_keys.contains(&KeyCode::KeyS);

        let x = (right as i8 - left as i8) as f32;
        let y = (down as i8 - up as i8) as f32;
        FrameInput::new(false, [x, y]).movement
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }

        let now = Instant::now();
        let dt = self
            .last_frame
            .replace(now)
            .map(|previous| now.duration_since(previous).as_secs_f32())
            .unwrap_or(0.0)
            .min(config::MAX_FRAME_DELTA_SECONDS);

        let physical_viewport = [size.width as f32, size.height as f32];
        let layout = ViewportLayout::new(physical_viewport);
        self.touch_stick.set_radius(76.0 * layout.scale());
        let logical_pointer = self
            .pointer_position
            .and_then(|point| layout.physical_to_logical(point));
        let input = FrameInput::new(
            std::mem::replace(&mut self.pointer_pressed, false),
            self.movement(),
        )
        .with_pointer_position(logical_pointer)
        .with_skill_pressed(std::mem::replace(&mut self.skill_pressed, [false; 15]))
        .with_skill_scroll_delta(std::mem::replace(&mut self.skill_scroll_delta, 0.0))
        .with_menu_scroll_delta(std::mem::replace(&mut self.menu_scroll_delta, 0.0));

        let logical_viewport = layout.logical_size();
        let game = self.game.get_or_insert_with(|| Game::new(logical_viewport));
        game.update(dt, input, logical_viewport);
        let frame = game.build_frame(physical_viewport);

        if let Some(renderer) = self.renderer.as_mut() {
            if let Err(error) = renderer.render(&frame) {
                eprintln!("HTAH renderer error: {error}");
                event_loop.exit();
            }
        }

        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

impl ApplicationHandler for NativeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(config::WINDOW_TITLE)
            .with_inner_size(PhysicalSize::new(
                config::REFERENCE_WIDTH,
                config::REFERENCE_HEIGHT,
            ));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("Failed to create the native HTAH window"),
        );
        let size = window.inner_size();

        // Re-apply after Winit creates the Android window and on every resume;
        // some system/window transitions can reset decor-view UI visibility.
        if let Some((vm, activity)) = self.android_immersive_handles {
            if let Err(error) = platform::enable_android_immersive_mode(
                vm as *mut std::ffi::c_void,
                activity as *mut std::ffi::c_void,
            ) {
                eprintln!("HTAH could not re-enable Android immersive mode: {error}");
            }
        }

        match pollster::block_on(WgpuRenderer::new(window.clone(), size, backend::current())) {
            Ok(renderer) => {
                self.renderer = Some(renderer);
                let layout = ViewportLayout::new([size.width as f32, size.height as f32]);
                self.game
                    .get_or_insert_with(|| Game::new(layout.logical_size()));
                self.last_frame = Some(Instant::now());
                self.window = Some(window);
            }
            Err(error) => {
                eprintln!(
                    "HTAH could not initialize {}: {error}",
                    backend::current().name()
                );
                event_loop.exit();
            }
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // Android may destroy the native surface while the app is backgrounded.
        // Drop the surface before the Window; the next resume creates a new one.
        self.renderer = None;
        self.window = None;
        self.last_frame = None;
        self.pressed_keys.clear();
        self.skill_pressed = [false; 15];
        self.skill_scroll_delta = 0.0;
        self.menu_scroll_delta = 0.0;
        self.skill_touch = None;
        self.menu_touch = None;
        self.touch_stick = TouchStick::default();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if self
            .window
            .as_ref()
            .is_some_and(|window| window.id() != window_id)
        {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size);
                }
            }
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer_position = Some([position.x as f32, position.y as f32]);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let vertical = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 40.0,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32,
                };
                if self.game.as_ref().is_some_and(Game::is_playing) {
                    self.skill_scroll_delta -= vertical;
                } else {
                    self.menu_scroll_delta -= vertical;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    match event.state {
                        ElementState::Pressed => {
                            self.pressed_keys.insert(code);
                            if code == KeyCode::Enter || code == KeyCode::Space {
                                self.pointer_pressed = true;
                                self.pointer_position = None;
                            }
                            let skill_slot = match code {
                                KeyCode::Digit1 => Some(0),
                                KeyCode::Digit2 => Some(1),
                                KeyCode::Digit3 => Some(2),
                                KeyCode::Digit4 => Some(3),
                                KeyCode::Digit5 => Some(4),
                                KeyCode::Digit6 => Some(5),
                                KeyCode::Digit7 => Some(6),
                                KeyCode::Digit8 => Some(7),
                                KeyCode::Digit9 => Some(8),
                                KeyCode::Digit0 => Some(9),
                                KeyCode::F1 => Some(10),
                                KeyCode::F2 => Some(11),
                                KeyCode::F3 => Some(12),
                                KeyCode::F4 => Some(13),
                                KeyCode::F5 => Some(14),
                                _ => None,
                            };
                            if let Some(slot) = skill_slot {
                                self.skill_pressed[slot] = true;
                            }
                        }
                        ElementState::Released => {
                            self.pressed_keys.remove(&code);
                        }
                    }
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => self.pointer_pressed = true,
            WindowEvent::Touch(touch) => {
                let point = [touch.location.x as f32, touch.location.y as f32];
                let physical_size = self
                    .window
                    .as_ref()
                    .map(|window| window.inner_size())
                    .unwrap_or_default();
                let physical_viewport = [physical_size.width as f32, physical_size.height as f32];
                let layout = ViewportLayout::new(physical_viewport);
                match touch.phase {
                    TouchPhase::Started => {
                        let playing = self.game.as_ref().is_some_and(Game::is_playing);
                        let logical = layout.physical_to_logical(point);
                        let inside_game = logical.is_some();
                        self.pointer_position = inside_game.then_some(point);
                        if !playing {
                            if let Some(position) = logical {
                                self.menu_touch = Some(MenuTouch {
                                    finger_id: touch.id,
                                    start_logical_y: position[1],
                                    last_logical_y: position[1],
                                    dragged: false,
                                });
                            }
                            return;
                        }
                        let is_left_movement_zone = inside_game
                            && playing
                            && point[0] <= physical_viewport[0] * 0.48
                            && point[1] >= physical_viewport[1] * 0.42;
                        let has_scrollable_skill_bar = self
                            .game
                            .as_ref()
                            .is_some_and(Game::has_scrollable_skill_bar);
                        let is_skill_strip_zone = inside_game
                            && playing
                            && has_scrollable_skill_bar
                            && point[0] >= physical_viewport[0] * 0.42
                            && point[1] >= physical_viewport[1] * 0.76;

                        if is_left_movement_zone {
                            self.touch_stick.set_radius(76.0 * layout.scale());
                            self.touch_stick.begin(touch.id, point);
                        } else if is_skill_strip_zone {
                            if let Some(position) = logical {
                                self.skill_touch = Some(SkillTouch {
                                    finger_id: touch.id,
                                    start_logical_x: position[0],
                                    last_logical_x: position[0],
                                    dragged: false,
                                });
                            }
                        } else if inside_game {
                            self.pointer_pressed = true;
                        }
                    }
                    TouchPhase::Moved => {
                        if let Some(mut menu_touch) = self
                            .menu_touch
                            .filter(|menu_touch| menu_touch.finger_id == touch.id)
                        {
                            if let Some(position) = layout.physical_to_logical(point) {
                                self.pointer_position = Some(point);
                                self.menu_scroll_delta += menu_touch.move_to(position[1]);
                                self.menu_touch = Some(menu_touch);
                            }
                        } else if let Some(mut skill_touch) = self
                            .skill_touch
                            .filter(|skill_touch| skill_touch.finger_id == touch.id)
                        {
                            if let Some(position) = layout.physical_to_logical(point) {
                                self.pointer_position = Some(point);
                                if !skill_touch.dragged
                                    && (position[0] - skill_touch.start_logical_x).abs() >= 6.0
                                {
                                    skill_touch.dragged = true;
                                    self.skill_scroll_delta +=
                                        skill_touch.start_logical_x - position[0];
                                } else if skill_touch.dragged {
                                    self.skill_scroll_delta +=
                                        skill_touch.last_logical_x - position[0];
                                }
                                skill_touch.last_logical_x = position[0];
                                self.skill_touch = Some(skill_touch);
                            }
                        } else {
                            self.touch_stick.update(touch.id, point);
                        }
                    }
                    TouchPhase::Ended => {
                        if let Some(menu_touch) = self
                            .menu_touch
                            .filter(|menu_touch| menu_touch.finger_id == touch.id)
                        {
                            if !menu_touch.dragged {
                                self.pointer_pressed = true;
                            }
                            self.pointer_position = Some(point);
                            self.menu_touch = None;
                        } else if let Some(skill_touch) = self
                            .skill_touch
                            .filter(|skill_touch| skill_touch.finger_id == touch.id)
                        {
                            if !skill_touch.dragged {
                                self.pointer_pressed = true;
                            }
                            self.pointer_position = Some(point);
                            self.skill_touch = None;
                        } else {
                            self.touch_stick.end(touch.id);
                        }
                    }
                    TouchPhase::Cancelled => {
                        self.skill_touch = self
                            .skill_touch
                            .filter(|skill_touch| skill_touch.finger_id != touch.id);
                        self.menu_touch = self
                            .menu_touch
                            .filter(|menu_touch| menu_touch.finger_id != touch.id);
                        self.touch_stick.end(touch.id);
                    }
                }
            }
            WindowEvent::Focused(focused) => {
                if focused {
                    // Android can restore system bars after an app/window focus
                    // transition. Re-apply immersive-sticky mode when focus returns.
                    if let Some((vm, activity)) = self.android_immersive_handles {
                        if let Err(error) = platform::enable_android_immersive_mode(
                            vm as *mut std::ffi::c_void,
                            activity as *mut std::ffi::c_void,
                        ) {
                            eprintln!("HTAH could not re-enable Android immersive mode after focus: {error}");
                        }
                    }
                } else {
                    self.pressed_keys.clear();
                    self.skill_pressed = [false; 15];
                    self.skill_scroll_delta = 0.0;
                    self.menu_scroll_delta = 0.0;
                    self.skill_touch = None;
                    self.menu_touch = None;
                    self.touch_stick = TouchStick::default();
                    self.pointer_pressed = false;
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

fn run_event_loop(event_loop: EventLoop<()>, android_immersive_handles: Option<(usize, usize)>) {
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = NativeApp {
        android_immersive_handles,
        ..NativeApp::default()
    };
    event_loop
        .run_app(&mut app)
        .expect("The HTAH native event loop failed");
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    if let Err(error) = platform::enable_android_immersive_mode(
        app.vm_as_ptr().cast(),
        app.activity_as_ptr().cast(),
    ) {
        eprintln!("HTAH could not enable Android immersive mode: {error}");
    }

    let immersive_handles = Some((app.vm_as_ptr() as usize, app.activity_as_ptr() as usize));
    let event_loop = EventLoop::builder()
        .with_android_app(app)
        .build()
        .expect("Failed to create Android event loop");
    run_event_loop(event_loop, immersive_handles);
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn run_desktop() {
    let event_loop = EventLoop::new().expect("Failed to create native event loop");
    run_event_loop(event_loop, None);
}

#[cfg(test)]
mod menu_touch_tests {
    use super::MenuTouch;

    #[test]
    fn vertical_menu_drag_scrolls_content_opposite_to_finger_motion() {
        let mut touch = MenuTouch {
            finger_id: 1,
            start_logical_y: 300.0,
            last_logical_y: 300.0,
            dragged: false,
        };
        assert_eq!(touch.move_to(297.0), 0.0);
        assert_eq!(touch.move_to(280.0), 17.0);
        assert!(touch.dragged);
        assert_eq!(touch.move_to(250.0), 30.0);
    }

    #[test]
    fn vertical_menu_tap_slop_does_not_create_scroll() {
        let mut touch = MenuTouch {
            finger_id: 1,
            start_logical_y: 100.0,
            last_logical_y: 100.0,
            dragged: false,
        };
        assert_eq!(touch.move_to(96.0), 0.0);
        assert!(!touch.dragged);
    }
}
