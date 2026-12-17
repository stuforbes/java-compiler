use std::cell::RefCell;
use std::rc::Rc;
use crate::compiler::DataType;

pub struct StateStack {
    top: Rc<RefCell<Layer>>,
}

impl StateStack {
    pub fn new() -> Self {
        Self { top: Layer::new_root() }
    }

    pub fn new_layer(&mut self) {
        let top = Rc::clone(&self.top);
        self.top = Layer::new_leaf(top)
    }

    pub fn drop_layer(&mut self) {
        let parent = self.top.borrow().parent.clone().expect("No parent exists");

        self.top = parent;
    }

    pub fn push(&mut self, name: &str, is_final: bool, data_type: DataType) -> u8 {
        self.top.borrow_mut().push(name.to_string(), is_final, data_type)
    }

    pub fn find(&self, name: &str) -> Option<(u8, bool)> {
        self.top.borrow().find_optional(name)
    }

    pub fn count(&self) -> u8 {
        self.top.borrow().count()
    }
}

#[allow(dead_code)]
struct LocalVariable {
    name: String,
    is_final: bool,
    slot: u8,
    data_type: DataType,
}

#[allow(dead_code)]
struct Layer {
    data: Vec<LocalVariable>,
    parent: Option<Rc<RefCell<Layer>>>,
    start_index: u8,
    next_slot: u8,
}
impl Layer {
    fn new_root() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self {
            data: vec![],
            parent: None,
            start_index: 0,
            next_slot: 0,
        }))
    }

    fn new_leaf(parent: Rc<RefCell<Layer>>) -> Rc<RefCell<Self>> {
        let start_index = parent.borrow().next_slot;

        Rc::new(RefCell::new(Self {
            data: vec![],
            parent: Some(parent),
            start_index,
            next_slot: start_index,
        }))
    }

    fn push(&mut self, name: String, is_final: bool, data_type: DataType) -> u8 {
        let slot = self.next_slot;
        self.next_slot += slot_width(&data_type);
        self.data.push(LocalVariable { name, is_final, slot, data_type }); // then push
        slot
    }

    pub fn find_optional(&self, name: &str) -> Option<(u8, bool)> {
        if let Some(var) = self.data.iter().find(|var| var.name == name) {
            return Some((var.slot, var.is_final))
        }
        self.parent.as_ref().and_then(|p| p.borrow().find_optional(name))
    }

    fn count(&self) -> u8 {
        self.next_slot
    }
}

fn slot_width(data_type: &DataType) -> u8 {
    match data_type {
        DataType::DoublePrimitive | DataType::LongPrimitive => 2,
        _ => 1,
    }
}
