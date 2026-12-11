use java_compiler::test_support::StateStack;

// Slot 0 holds `args`, so the first local declared in main() gets slot 1.

#[test]
fn should_allocate_sequential_slots_in_a_single_layer() {
    let mut stack = StateStack::new();
    stack.new_layer();

    assert_eq!(1, stack.push("first", false));
    assert_eq!(2, stack.push("second", false));
}

#[test]
fn should_continue_slot_numbering_from_parent_layer() {
    let mut stack = StateStack::new();
    stack.new_layer();
    stack.push("outer", false);

    stack.new_layer();
    let inner = stack.push("inner", false);

    assert_eq!(2, inner, "inner variable must not reuse the outer variable's slot");
}

#[test]
fn should_resolve_variables_in_child_layer_to_their_own_slots() {
    let mut stack = StateStack::new();
    stack.new_layer();
    stack.push("outer", false);

    stack.new_layer();
    stack.push("inner", false);

    assert_eq!(1, stack.find("outer").unwrap().0);
    assert_eq!(2, stack.find("inner").unwrap().0);
}

#[test]
fn should_count_locals_across_all_layers() {
    let mut stack = StateStack::new();
    stack.new_layer();
    stack.push("outer", false);

    stack.new_layer();
    stack.push("inner", false);

    assert_eq!(2, stack.count());
}
