use std::fs::File;
use std::io::{self, Read};

fn read_file_as_string(file_path: &str) -> Result<String, io::Error> {
    let mut buf = String::new();
    File::open(file_path)?.read_to_string(&mut buf)?;
    return Ok(buf);
}

fn main() {
    let content = read_file_as_string("./test.txt").expect("failed to open file");
    println!("file content is: {content}");
}
