use crate::mapping::action::InputAction;
use crate::mapping::binding::{BindingConfig, InputBinding};
use crate::state::advanced::AdvancedInputState;
use crate::types::GamepadId;
use std::collections::HashMap;

#[derive(Default, Clone)]
pub struct InputMap {
    bindings: HashMap<InputAction, Vec<BindingConfig>>,
}

impl InputMap {
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
        }
    }

    pub fn bind(&mut self, action: InputAction, binding: BindingConfig) {
        self.bindings.entry(action).or_default().push(binding);
    }

    pub fn resolve(
        &self,
        action: InputAction,
        input: &AdvancedInputState,
        gamepad_id: Option<GamepadId>,
    ) -> f32 {
        let bindings = match self.bindings.get(&action) {
            Some(b) => b,
            None => return 0.0,
        };

        // Return maximum absolute value from all bindings
        let mut max_val: f32 = 0.0;

        for binding in bindings {
            let raw_val = match binding.input {
                InputBinding::Key(k) => {
                    if input.is_key_down(k) {
                        1.0
                    } else {
                        0.0
                    }
                }
                InputBinding::MouseButton(b) => {
                    if input.is_mouse_button_down(b) {
                        1.0
                    } else {
                        0.0
                    }
                }
                InputBinding::GamepadButton(b) => {
                    if let Some(id) = gamepad_id {
                        if let Some(gp) = input.gamepads.get(id) {
                            if gp.is_button_down(b) {
                                1.0
                            } else {
                                0.0
                            }
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    }
                }
                InputBinding::GamepadAxis(a) => {
                    if let Some(id) = gamepad_id {
                        if let Some(gp) = input.gamepads.get(id) {
                            gp.get_axis(a)
                        } else {
                            0.0
                        }
                    } else {
                        0.0
                    }
                }
            };

            // Apply processing
            let mut processed = raw_val;

            // Deadzone (simple)
            if processed.abs() < binding.deadzone {
                processed = 0.0;
            }

            // Scale
            processed *= binding.scale;

            if processed.abs() > max_val.abs() {
                max_val = processed;
            }
        }

        max_val
    }

    pub fn is_active(
        &self,
        action: InputAction,
        input: &AdvancedInputState,
        gamepad_id: Option<GamepadId>,
        threshold: f32,
    ) -> bool {
        self.resolve(action, input, gamepad_id).abs() >= threshold
    }
}
