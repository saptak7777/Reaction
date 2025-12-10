use crate::state::advanced::AdvancedInputState;
use archetype_ecs::prelude::*;

pub fn end_input_frame_system(input: &mut AdvancedInputState, delta_time_ms: f32) {
    input.end_frame(delta_time_ms);
}

pub struct ReactionPlugin;

impl ReactionPlugin {
    pub fn setup(world: &mut World) {
        world.insert_resource(AdvancedInputState::new());
    }
}
