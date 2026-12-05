#![expect(clippy::print_stdout, reason = "the binary reports its result on stdout")]

use java_compiler::compile;
use java_compiler::tools::counting_allocator::counting_allocator;

mod io;

fn main() {
    env_logger::init();
    // let result = compile("samples/Simple.java");
    let result = compile("samples/StringVariableAssignment.java");

    match result {
        Ok(_) => {
            println!("File written successfully")
        }
        Err(e) => {
            println!("There was an error compiling {:?}", e);
        }
    }

    println!("Allocations: {:}", counting_allocator());
}
