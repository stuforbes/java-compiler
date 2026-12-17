
mod tests {
    use java_compiler::test_support::StateStack;
    use java_compiler::test_support::DataType;

    #[test]
    fn should_allocate_sequential_slots_in_a_single_layer() {
        let mut stack = StateStack::new();
        stack.new_layer();

        assert_eq!(0, stack.push("first", false, DataType::IntPrimitive));
        assert_eq!(1, stack.push("second", false, DataType::BooleanPrimitive));
    }

    #[test]
    fn should_continue_slot_numbering_from_parent_layer() {
        let mut stack = StateStack::new();
        stack.new_layer();
        stack.push("outer", false, DataType::BytePrimitive);

        stack.new_layer();
        let inner = stack.push("inner", false, DataType::BooleanPrimitive);

        assert_eq!(1, inner, "inner variable must not reuse the outer variable's slot");
    }

    #[test]
    fn should_resolve_variables_in_child_layer_to_their_own_slots() {
        let mut stack = StateStack::new();
        stack.new_layer();
        stack.push("outer", false, DataType::BooleanPrimitive);

        stack.new_layer();
        stack.push("inner", false, DataType::BooleanPrimitive);

        assert_eq!(0, stack.find("outer").unwrap().0);
        assert_eq!(1, stack.find("inner").unwrap().0);
    }

    #[test]
    fn should_count_locals_across_all_layers() {
        let mut stack = StateStack::new();
        stack.new_layer();
        stack.push("outer", false, DataType::BooleanPrimitive);

        stack.new_layer();
        stack.push("inner", false, DataType::BooleanPrimitive);

        assert_eq!(2, stack.count());
    }

    #[test]
    fn should_skip_a_slot_after_a_long() {
        let mut stack = StateStack::new();
        stack.new_layer();

        assert_eq!(0, stack.push("a", false, DataType::LongPrimitive));  // long a  -> slots 0, 1
        assert_eq!(2, stack.push("b", false, DataType::IntPrimitive));  // int b   -> slot 2
    }

    #[test]
    fn should_skip_a_slot_after_a_double() {
        let mut stack = StateStack::new();
        stack.new_layer();

        assert_eq!(0, stack.push("a", false, DataType::DoublePrimitive));  // double a -> slots 0, 1
        assert_eq!(2, stack.push("b", false, DataType::Object("java/lang/Object".to_string())));  // String b -> slot 2
    }

    #[test]
    fn should_allocate_mixed_width_slots_in_declaration_order() {
        let mut stack = StateStack::new();
        stack.new_layer();

        stack.push("a", false, DataType::LongPrimitive);  // long a   -> slots 0, 1
        stack.push("b", false, DataType::IntPrimitive);  // int b    -> slot 2
        stack.push("c", false, DataType::DoublePrimitive);  // double c -> slots 3, 4
        stack.push("d", false, DataType::Object("java/lang/String".to_string()));  // String d -> slot 5

        assert_eq!(0, stack.find("a").unwrap().0);
        assert_eq!(2, stack.find("b").unwrap().0);
        assert_eq!(3, stack.find("c").unwrap().0);
        assert_eq!(5, stack.find("d").unwrap().0);
    }

    #[test]
    fn should_continue_after_a_wide_variable_in_parent_layer() {
        let mut stack = StateStack::new();
        stack.new_layer();
        stack.push("outer", false, DataType::DoublePrimitive);  // double outer -> slots 0, 1

        stack.new_layer();
        let inner = stack.push("inner", false, DataType::IntPrimitive);  // int inner -> slot 2

        assert_eq!(2, inner, "inner variable must not reuse the second slot of a double");
    }

    #[test]
    fn should_count_two_slots_for_each_long_and_double() {
        let mut stack = StateStack::new();
        stack.new_layer();

        stack.push("a", false, DataType::LongPrimitive);  // long a   -> 2 slots
        stack.push("b", false, DataType::IntPrimitive);  // int b    -> 1 slot
        stack.push("c", false, DataType::DoublePrimitive);  // double c -> 2 slots

        assert_eq!(5, stack.count(), "count() feeds max_locals, so it must include the extra slots");
    }
}