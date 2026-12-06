use std::fs::File;
use std::io::Read;

#[derive(Debug)]
pub struct NumCounter {
    num: u32,
    count: u32,
}

impl NumCounter {
    pub fn new(num: u32) -> Self {
        Self { num, count: 1 }
    }

    pub fn increment(&mut self) {
        self.count += 1;
    }

    pub fn num(&self) -> u32 {
        self.num
    }

    pub fn get_count(&self) -> u32 {
        self.count
    }
}

impl PartialOrd for NumCounter {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.count.partial_cmp(&other.count)
    }
}

impl Ord for NumCounter {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.count.cmp(&other.count)
    }
}

impl PartialEq for NumCounter {
    fn eq(&self, other: &Self) -> bool {
        self.count == other.count
    }
}

impl Eq for NumCounter {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::open("d1/input.txt")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let mut counters: Vec<NumCounter> = Vec::new();
    for num_str in contents.split_terminator('\n') {
        let num: u32 = num_str.parse()?;
        if let Some(counter) = counters
            .iter_mut()
            .find_map(|n| (n.num() == num).then_some(n))
        {
            counter.increment();
        } else {
            counters.push(NumCounter::new(num));
        }
    }

    counters.sort_by(|a, b| a.cmp(b));

    let most_common = counters.pop().expect("balls").num();
    let second_most = counters.pop().expect("balls 2").num();
    let third_most = counters.pop().expect("balls 3").num();

    let least_common = counters[0].num();
    let second_least = counters[1].num();
    let third_least = counters[2].num();

    print!("{}, {}, {}\n", most_common, second_most, third_most);
    print!(
        "The answer is therefore {}.\n",
        most_common * second_most * third_most
    );

    print!(
        "The 3 least common is {}\n",
        least_common * second_least * third_least
    );

    Ok(())
}
