use crate::state::gamepad::GamepadsState;
use crate::state::keyboard::KeyboardState;
use crate::state::mouse::MouseState;
use crate::types::*;

#[derive(Default)]
pub struct AdvancedInputState {
    pub keyboard: KeyboardState,
    pub mouse: MouseState,
    pub gamepads: GamepadsState,
    pub frame: u32,
    pub time: f64,
}

impl AdvancedInputState {
    pub fn new() -> Self {
        Self {
            keyboard: KeyboardState::new(),
            mouse: MouseState::new(),
            gamepads: GamepadsState::new(),
            frame: 0,
            time: 0.0,
        }
    }

    pub fn end_frame(&mut self, delta_time_ms: f32) {
        self.frame += 1;
        self.time += delta_time_ms as f64;

        self.keyboard.end_frame(delta_time_ms);
        self.mouse.end_frame(delta_time_ms);
        self.gamepads.end_frame();
    }

    // Helper accessors
    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keyboard.is_down(key)
    }

    pub fn was_key_just_pressed(&self, key: KeyCode) -> bool {
        self.keyboard.was_just_pressed(key)
    }

    pub fn is_mouse_button_down(&self, button: MouseButton) -> bool {
        self.mouse.is_button_down(button)
    }

    pub fn get_mouse_position(&self) -> (f32, f32) {
        self.mouse.position
    }
}
