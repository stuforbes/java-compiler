use log::debug;

pub struct Log {
    depth: u8,
}
impl Log {
    pub fn new() -> Self {
        Self {
            depth: 0
        }
    }

    pub fn down(&mut self) {
        self.depth = self.depth + 1
    }

    pub fn up(&mut self) {
        if self.depth == 0 {
            panic!("Trying to move up when depth is already 0")
        }
        self.depth = self.depth - 1
    }

    pub fn debug(&self, message: &str) {
        let mut s = String::new();
        for _i in 0..self.depth {
            s.push('\t');
        }
        s.push_str(message);
        debug!("{}", s);
    }
}