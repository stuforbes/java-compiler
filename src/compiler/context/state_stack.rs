use std::cell::RefCell;
use std::rc::Rc;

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

    pub fn push(&mut self, name: &str, is_final: bool) -> u8 {
        self.top.borrow_mut().push(name.to_string(), is_final)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.top.borrow().contains(name)
    }

    pub fn is_final(&self, name: &str) -> bool {
        self.top.borrow().is_final(name)
    }

    pub fn get(&self, name: &str) -> u8 {
        self.top.borrow().get(name)
    }
    
    pub fn count(&self) -> u8 {
        self.top.borrow().count()
    }
}

#[derive(PartialOrd, PartialEq)]
struct LocalVariable {
    name: String,
    is_final: bool,
}

struct Layer {
    data: Vec<LocalVariable>,
    parent: Option<Rc<RefCell<Layer>>>,
    start_index: u8,
}
impl Layer {
    fn new_root() -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Self { data: vec![], parent: None, start_index: 0 }))
    }

    fn new_leaf(parent: Rc<RefCell<Layer>>) -> Rc<RefCell<Self>> {
        let start_index = {
            let parent_layer = &parent.borrow();
            parent_layer.start_index + parent_layer.data.len() as u8
        };

        Rc::new(RefCell::new(Self {
            data: vec![],
            parent: Some(parent),
            start_index: start_index
        }))
    }

    fn push(&mut self, name: String, is_final: bool) -> u8 {
        self.data.push(LocalVariable { name, is_final });
        self.start_index + self.data.len() as u8
    }

    fn contains(&self, name: &str) -> bool {
        self.find_optional(name).is_some()
    }

    fn is_final(&self, name: &str) -> bool {
        self.find(name).1
    }

    fn get(&self, name: &str) -> u8 {
        self.find(name).0
    }
    
    fn count(&self) -> u8 {
        self.start_index + self.data.len() as u8
    }

    fn find_optional(&self, name: &str) -> Option<(u8, bool)> {
        if let Some(position) = self.data.iter().position(|v| v.name == name) {
            let slot = self.start_index + position as u8 + 1;   // +1: slot 0 is `args`
            return Some((slot, self.data[position].is_final));
        }
        self.parent.as_ref().and_then(|p| p.borrow().find_optional(name))
    }

    fn find(&self, name: &str) -> (u8, bool) {
        self.find_optional(name)
            .expect(format!("Could not find variable {} in stack", name).as_str())
    }
}
