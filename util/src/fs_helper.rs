use std::{fs::File, io::Read, str::FromStr};

pub fn read_file_to_string(path: &str) -> String {
    let mut file = File::open(path).unwrap();
    let mut string = String::new();
    file.read_to_string(&mut string).unwrap();
    string
}

pub fn read_file_to_u8(path: &str) -> Vec<u8> {
    let mut file = File::open(path).unwrap();
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).unwrap();
    buf
}

pub fn read_file_to_char(path: &str) -> Vec<char> {
    let buf = read_file_to_u8(path);
    buf.into_iter()
        .map(|c| char::from_u32(c as u32).unwrap())
        .collect()
}

pub fn read_file_to_lines(path: &str) -> Vec<String> {
    let output = read_file_to_string(path);
    output
        .lines()
        .map(|s| String::from_str(s).unwrap())
        .collect()
}
