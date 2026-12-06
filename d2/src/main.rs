use std::{fs::File, io::Read};

pub fn read_file(file_name: &str) -> Vec<char> {
    let mut file = File::open(file_name).unwrap();
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).unwrap();
    contents
        .into_iter()
        .map(|c| char::from_u32(c as u32).unwrap())
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
pub enum Stops {
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Red = 6,
}

impl Stops {
    pub fn distance(&self, other: Self) -> u32 {
        if *self == other {
            6
        } else if other > *self {
            other as u32 - *self as u32
        } else {
            (other as u32 + 6) - *self as u32
        }
    }

    pub fn from_char(letter: char) -> Self {
        match letter {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => panic!(),
        }
    }
}

pub struct Robot {
    current_stop: Stops,
    distance_traveled: u32,
}

impl Robot {
    pub fn new() -> Self {
        Self {
            current_stop: Stops::Red,
            distance_traveled: 0,
        }
    }

    pub fn travel(&mut self, stop: Stops) {
        self.distance_traveled += self.current_stop.distance(stop);
        self.current_stop = stop;
    }
}

pub fn main() {
    let contents = read_file("d2/input.txt");

    let mut contents: Vec<Stops> = contents.into_iter().map(|c| Stops::from_char(c)).collect();
    contents.sort();
    contents.reverse();

    let mut robot = Robot::new();
    for stop in contents {
        robot.travel(stop);
    }
    println!("The final distance is {:?}.", robot.distance_traveled);
}
