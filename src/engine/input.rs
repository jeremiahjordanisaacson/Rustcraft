use std::collections::HashSet;
use winit::event::{ElementState, KeyEvent, MouseButton};
use winit::keyboard::{KeyCode, PhysicalKey};

pub struct InputHandler {
    pressed_keys: HashSet<KeyCode>,
    just_pressed_keys: HashSet<KeyCode>,
    mouse_delta: (f64, f64),
    last_mouse_pos: Option<(f64, f64)>,
    mouse_buttons: HashSet<MouseButton>,
    just_pressed_buttons: HashSet<MouseButton>,
    scroll_delta: f32,
    focused: bool,
    sensitivity: f32,
}

impl InputHandler {
    pub fn new() -> Self {
        Self {
            pressed_keys: HashSet::new(),
            just_pressed_keys: HashSet::new(),
            mouse_delta: (0.0, 0.0),
            last_mouse_pos: None,
            mouse_buttons: HashSet::new(),
            just_pressed_buttons: HashSet::new(),
            scroll_delta: 0.0,
            focused: true,
            sensitivity: 0.003,  // Increased for more responsive feel
        }
    }

    pub fn process_keyboard(&mut self, event: &KeyEvent) {
        if let PhysicalKey::Code(key_code) = event.physical_key {
            match event.state {
                ElementState::Pressed => {
                    if !self.pressed_keys.contains(&key_code) {
                        self.just_pressed_keys.insert(key_code);
                    }
                    self.pressed_keys.insert(key_code);
                }
                ElementState::Released => {
                    self.pressed_keys.remove(&key_code);
                }
            }
        }
    }

    pub fn process_mouse_button(&mut self, button: MouseButton, state: ElementState) {
        match state {
            ElementState::Pressed => {
                if !self.mouse_buttons.contains(&button) {
                    self.just_pressed_buttons.insert(button);
                }
                self.mouse_buttons.insert(button);
            }
            ElementState::Released => {
                self.mouse_buttons.remove(&button);
            }
        }
    }

    pub fn process_mouse_move(&mut self, x: f64, y: f64) {
        if !self.focused {
            return;
        }

        if let Some((last_x, last_y)) = self.last_mouse_pos {
            self.mouse_delta.0 += x - last_x;
            self.mouse_delta.1 += y - last_y;
        }
        self.last_mouse_pos = Some((x, y));
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.pressed_keys.clear();
            self.mouse_buttons.clear();
            self.last_mouse_pos = None;
        }
    }

    pub fn end_frame(&mut self) {
        self.mouse_delta = (0.0, 0.0);
        self.scroll_delta = 0.0;
        self.just_pressed_keys.clear();
        self.just_pressed_buttons.clear();
    }

    pub fn process_scroll(&mut self, delta: f32) {
        self.scroll_delta += delta;
    }

    pub fn scroll_delta(&self) -> f32 {
        self.scroll_delta
    }

    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    pub fn is_key_just_pressed(&self, key: KeyCode) -> bool {
        self.just_pressed_keys.contains(&key)
    }

    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        self.mouse_buttons.contains(&button)
    }

    pub fn is_mouse_button_just_pressed(&self, button: MouseButton) -> bool {
        self.just_pressed_buttons.contains(&button)
    }

    pub fn mouse_delta(&self) -> (f32, f32) {
        (
            self.mouse_delta.0 as f32 * self.sensitivity,
            self.mouse_delta.1 as f32 * self.sensitivity,
        )
    }

    pub fn movement_vector(&self) -> glam::Vec3 {
        let mut movement = glam::Vec3::ZERO;

        if self.is_key_pressed(KeyCode::KeyW) {
            movement.z -= 1.0;
        }
        if self.is_key_pressed(KeyCode::KeyS) {
            movement.z += 1.0;
        }
        if self.is_key_pressed(KeyCode::KeyA) {
            movement.x -= 1.0;
        }
        if self.is_key_pressed(KeyCode::KeyD) {
            movement.x += 1.0;
        }

        if movement.length_squared() > 0.0 {
            movement = movement.normalize();
        }

        movement
    }

    pub fn is_jumping(&self) -> bool {
        self.is_key_pressed(KeyCode::Space)
    }

    pub fn is_sprinting(&self) -> bool {
        self.is_key_pressed(KeyCode::ControlLeft)
    }

    pub fn is_sneaking(&self) -> bool {
        self.is_key_pressed(KeyCode::ShiftLeft)
    }
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}
