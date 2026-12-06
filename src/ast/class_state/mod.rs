use crate::ast::class_state::state_machine::StateMachine;

mod class_state;
mod class_state_machine_factory;
mod state_machine;

pub(super) use class_state::ClassState;

pub(super) fn load_state_machine() -> StateMachine<ClassState> {
    class_state_machine_factory::load()
}