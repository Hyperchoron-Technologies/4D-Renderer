mod math4d;
mod project4d;
mod render3d;

use anyhow::Result;
use glam::Vec4;
use std::sync::Arc;
use std::time::Instant;
use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

#[derive(Default)]
struct InputState {
    forward: bool,
    backward: bool,
    left: bool,
    right: bool,
    up: bool,
    down: bool,
}

struct AppState {
    window: Arc<Window>,
    renderer: render3d::Renderer,
    tesseract_vertices: Vec<Vec4>,
    last_frame_time: Instant,
    frame_count: u32,
    fps_timer: Instant,
    current_fps: f32,
    input: InputState,
}

impl AppState {
    fn update(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame_time).as_secs_f32();
        self.last_frame_time = now;

        // Update FPS counter
        self.frame_count += 1;
        let fps_elapsed = (now - self.fps_timer).as_secs_f32();
        if fps_elapsed >= 0.5 {
            self.current_fps = self.frame_count as f32 / fps_elapsed;
            self.frame_count = 0;
            self.fps_timer = now;
            
            // Update window title with FPS
            self.window.set_title(&format!("4D Tesseract Renderer - {:.0} FPS", self.current_fps));
        }

        // Apply continuous movement based on held keys
        let speed = 3.0 * dt; // Frame-rate independent movement
        
        if self.input.forward {
            self.renderer.camera.move_forward(speed);
        }
        if self.input.backward {
            self.renderer.camera.move_forward(-speed);
        }
        if self.input.right {
            self.renderer.camera.move_right(speed);
        }
        if self.input.left {
            self.renderer.camera.move_right(-speed);
        }
        if self.input.up {
            self.renderer.camera.move_up(speed);
        }
        if self.input.down {
            self.renderer.camera.move_up(-speed);
        }

        // Update 4D tesseract rotation
        math4d::update_tesseract(&mut self.tesseract_vertices, dt);

        // Project to 3D
        let projected_3d = project4d::project_vertices(&self.tesseract_vertices);

        // Generate cube vertices for the hologram boundary
        let cube_vertices = render3d::generate_cube_vertices(1.5);

        // Update renderer geometry
        self.renderer.update_geometry(&cube_vertices, &projected_3d);
        self.renderer.update_camera();
    }

    fn handle_keyboard(&mut self, key: KeyCode, state: ElementState, event_loop: &ActiveEventLoop) {
        let pressed = state == ElementState::Pressed;
        
        match key {
            KeyCode::KeyW => self.input.forward = pressed,
            KeyCode::KeyS => self.input.backward = pressed,
            KeyCode::KeyA => self.input.left = pressed,
            KeyCode::KeyD => self.input.right = pressed,
            KeyCode::Space => self.input.up = pressed,
            KeyCode::ShiftLeft => self.input.down = pressed,
            KeyCode::Escape => {
                if pressed {
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn handle_mouse_motion(&mut self, delta_x: f64, delta_y: f64) {
        let sensitivity = 0.002;
        self.renderer.camera.yaw += delta_x as f32 * sensitivity;
        self.renderer.camera.pitch -= delta_y as f32 * sensitivity;
        
        // Clamp pitch to avoid gimbal lock
        self.renderer.camera.pitch = self.renderer.camera.pitch.clamp(
            -std::f32::consts::FRAC_PI_2 + 0.1,
            std::f32::consts::FRAC_PI_2 - 0.1,
        );
    }

    fn render(&mut self) {
        self.update();
        
        match self.renderer.render() {
            Ok(_) => {}
            Err(wgpu::SurfaceError::Lost) => {
                let width = self.renderer.config.width;
                let height = self.renderer.config.height;
                self.renderer.resize(width, height);
            }
            Err(wgpu::SurfaceError::OutOfMemory) => {
                eprintln!("Out of memory!");
                std::process::exit(1);
            }
            Err(e) => eprintln!("Render error: {:?}", e),
        }
    }
}

struct App {
    state: Option<AppState>,
}

impl App {
    fn new() -> Self {
        Self { state: None }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() {
            let window_attributes = Window::default_attributes()
                .with_title("4D Tesseract Renderer")
                .with_inner_size(winit::dpi::LogicalSize::new(1280, 720));
            
            let window = Arc::new(event_loop.create_window(window_attributes).unwrap());
            
            // Lock and hide cursor
            let _ = window.set_cursor_grab(winit::window::CursorGrabMode::Confined)
                .or_else(|_| window.set_cursor_grab(winit::window::CursorGrabMode::Locked));
            window.set_cursor_visible(false);
            
            let renderer = pollster::block_on(render3d::Renderer::new(window.clone())).unwrap();
            let tesseract_vertices = math4d::generate_tesseract();
            
            self.state = Some(AppState {
                window,
                renderer,
                tesseract_vertices,
                last_frame_time: Instant::now(),
                frame_count: 0,
                fps_timer: Instant::now(),
                current_fps: 0.0,
                input: InputState::default(),
            });
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        let Some(state) = &mut self.state else {
            return;
        };

        if let DeviceEvent::MouseMotion { delta } = event {
            state.handle_mouse_motion(delta.0, delta.1);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = &mut self.state else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            
            WindowEvent::Resized(physical_size) => {
                state.renderer.resize(physical_size.width, physical_size.height);
            }
            
            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(key_code),
                    state: key_state,
                    ..
                },
                ..
            } => {
                state.handle_keyboard(key_code, key_state, event_loop);
            }
            
            WindowEvent::RedrawRequested => {
                state.render();
                state.window.request_redraw();
            }
            
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(state) = &self.state {
            state.window.request_redraw();
        }
    }
}

fn main() -> Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);
    
    let mut app = App::new();
    event_loop.run_app(&mut app)?;
    
    Ok(())
}
