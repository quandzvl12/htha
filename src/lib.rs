use std::{collections::HashSet, sync::Arc, time::Instant};

use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, MouseButton, TouchPhase, WindowEvent},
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

#[derive(Default)]
struct NativeApp {
    window: Option<Arc<Window>>,
    renderer: Option<WgpuRenderer>,
    game: Option<Game>,
    pressed_keys: HashSet<KeyCode>,
    pointer_pressed: bool,
    pointer_position: Option<[f32; 2]>,
    skill_pressed: [bool; 3],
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
        .with_skill_pressed(std::mem::replace(&mut self.skill_pressed, [false; 3]));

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
        self.skill_pressed = [false; 3];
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
                match touch.phase {
                    TouchPhase::Started => {
                        let playing = self.game.as_ref().is_some_and(Game::is_playing);
                        let physical_size = self
                            .window
                            .as_ref()
                            .map(|window| window.inner_size())
                            .unwrap_or_default();
                        let physical_viewport =
                            [physical_size.width as f32, physical_size.height as f32];
                        let layout = ViewportLayout::new(physical_viewport);
                        let inside_game = layout.physical_to_logical(point).is_some();
                        self.pointer_position = inside_game.then_some(point);
                        let is_left_movement_zone = inside_game
                            && playing
                            && point[0] <= physical_viewport[0] * 0.48
                            && point[1] >= physical_viewport[1] * 0.42;
                        if is_left_movement_zone {
                            self.touch_stick.set_radius(76.0 * layout.scale());
                            self.touch_stick.begin(touch.id, point);
                        } else if inside_game {
                            self.pointer_pressed = true;
                        }
                    }
                    TouchPhase::Moved => {
                        self.touch_stick.update(touch.id, point);
                    }
                    TouchPhase::Ended | TouchPhase::Cancelled => {
                        self.touch_stick.end(touch.id);
                    }
                }
            }
            WindowEvent::Focused(false) => {
                self.pressed_keys.clear();
                self.skill_pressed = [false; 3];
                self.touch_stick = TouchStick::default();
                self.pointer_pressed = false;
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

fn run_event_loop(
    event_loop: EventLoop<()>,
    android_immersive_handles: Option<(usize, usize)>,
) {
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

    let immersive_handles = Some((
        app.vm_as_ptr() as usize,
        app.activity_as_ptr() as usize,
    ));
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
