use crate::types::{GamepadAxis, GamepadButton, KeyCode, MouseButton};
#[cfg(feature = "config-files")]
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "config-files", derive(Serialize, Deserialize))]
pub enum InputBinding {
    Key(KeyCode),
    MouseButton(MouseButton),
    GamepadButton(GamepadButton),
    GamepadAxis(GamepadAxis),
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "config-files", derive(Serialize, Deserialize))]
pub struct BindingConfig {
    pub input: InputBinding,

    #[cfg_attr(feature = "config-files", serde(default))]
    pub deadzone: f32, // For axes

    #[cfg_attr(feature = "config-files", serde(default = "default_scale"))]
    pub scale: f32, // Multiplier (e.g., -1.0 for inverted)

                    // Phase 6 will add modifiers (Shift/Ctrl)
}

#[allow(dead_code)]
fn default_scale() -> f32 {
    1.0
}

impl BindingConfig {
    pub fn new(input: InputBinding) -> Self {
        Self {
            input,
            deadzone: 0.1,
            scale: 1.0,
        }
    }

    pub fn with_scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }
}
