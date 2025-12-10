use crate::mapping::action::InputAction;
use crate::mapping::resolver::InputMap;
use crate::state::advanced::AdvancedInputState;
use crate::types::GamepadId;

#[derive(Clone)]
pub struct InputContext {
    pub priority: i32,
    pub mappings: InputMap,
    pub active: bool,
    pub blocks_lower_priority: bool,
}

impl InputContext {
    pub fn new(priority: i32, mappings: InputMap) -> Self {
        Self {
            priority,
            mappings,
            active: true,
            blocks_lower_priority: false,
        }
    }
}

pub struct ContextStack {
    contexts: Vec<InputContext>,
}

impl Default for ContextStack {
    fn default() -> Self {
        Self::new()
    }
}

impl ContextStack {
    pub fn new() -> Self {
        Self {
            contexts: Vec::new(),
        }
    }

    pub fn push(&mut self, context: InputContext) {
        self.contexts.push(context);
        self.sort();
    }

    fn sort(&mut self) {
        // High priority first
        self.contexts.sort_by(|a, b| b.priority.cmp(&a.priority));
    }

    pub fn resolve(
        &self,
        action: InputAction,
        input: &AdvancedInputState,
        gamepad_id: Option<GamepadId>,
    ) -> f32 {
        for context in &self.contexts {
            if !context.active {
                continue;
            }

            let val = context.mappings.resolve(action, input, gamepad_id);
            if val.abs() > 0.0 {
                return val; // First active context handles it
            }

            if context.blocks_lower_priority {
                break;
            }
        }
        0.0
    }
}
