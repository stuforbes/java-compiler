use crate::ast::class_state::state_machine::StateMachine;

mod class_state_machine_factory;
pub mod state_machine;

pub use class_state_machine_factory::ClassState;

pub fn load_state_machine() -> StateMachine<ClassState> {
    class_state_machine_factory::load()
}