#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Buttons {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace,
}

impl Buttons {
    pub fn from_str(str: &str) -> Self {
        let numbers: Vec<u32> = str
            .split("->")
            .filter_map(|s| {
                str::parse::<u32>(
                    &s.chars()
                        .filter(|c| char::is_numeric(*c))
                        .collect::<String>(),
                )
                .ok()
            })
            .collect();
        if str.contains('*') {
            Self::Multiply(numbers[0])
        } else if str.contains('/') {
            Self::Divide(numbers[0])
        } else if str.contains("->") {
            Self::Replace(numbers[0], numbers[1])
        } else if str.contains("oct") {
            Self::Octal
        } else if str.contains("bksp") {
            Self::Backspace
        } else {
            Self::Append(numbers[0])
        }
    }

    pub fn press_button(&self, input: u32) -> u32 {
        match self {
            Self::Append(i) => (input * 10) + i,
            Self::Multiply(i) => input * i,
            Self::Divide(i) => input / i,
            Self::Replace(a, b) => {
                let mut digits: Vec<u32> = Vec::new();
                if input == 0 {
                    digits.push(0)
                }
                let mut value = input;

                while value > 0 {
                    digits.push(value % 10);
                    value /= 10;
                }

                let digits: Vec<u32> = digits
                    .into_iter()
                    .map(|d| if d == *a { *b } else { d })
                    .collect();

                let mut result = 0;
                for digit in digits.into_iter().rev() {
                    result *= 10;
                    result += digit;
                }

                result
            }
            Self::Octal => {
                let mut value = input * 8;
                let mut result = 0;
                let mut power = 0;
                while value / 8 > 0 {
                    value /= 8;
                    result += (value % 8) * 10_u32.pow(power);
                    power += 1;
                }
                result
            }
            Self::Backspace => input / 10,
        }
    }
}

fn main() {
    let input = include_str!("../input.txt");
    let buttons: Vec<Buttons> = input
        .split_terminator(' ')
        .map(|b| Buttons::from_str(b))
        .collect();

    // let numbers_created = part_1(buttons);

    let numbers_created = part_2(buttons);

    println!("Numbers created: {numbers_created:?}");
    let sum: u32 = numbers_created.iter().sum();
    println!("The final sum is {sum:?}");
}

fn part_1(buttons: Vec<Buttons>) -> Vec<u32> {
    let mut numbers_created: Vec<u32> = Vec::new();

    for a in 0..=buttons.len() {
        for b in 0..=buttons.len() {
            for c in 0..=buttons.len() {
                let mut but: Vec<Buttons> = Vec::with_capacity(3);
                if a < buttons.len() {
                    but.push(buttons[a]);
                }

                if b < buttons.len() {
                    but.push(buttons[b]);
                }

                if c < buttons.len() {
                    but.push(buttons[c]);
                }
                let mut num = 0;
                for button in but {
                    num = button.press_button(num);
                }

                if !numbers_created.contains(&num) {
                    numbers_created.push(num);
                }
            }
        }
    }

    numbers_created
}

fn part_2(buttons: Vec<Buttons>) -> Vec<u32> {
    let mut numbers_created: Vec<u32> = Vec::new();

    let mut button_index: Vec<usize> = Vec::new();
    button_index.push(0);
    let limit = buttons.len();
    let mut new_number_since_zero = false;
    let mut has_loop_finished = false;
    while !has_loop_finished {
        let mut num = 0;
        for b in button_index.clone() {
            // println!("{button_index:?}");
            let next_num = buttons[b].press_button(num);

            if next_num >= 10000 {
                break;
            }

            num = next_num;
        }

        for i in button_index.iter_mut() {
            if *i == limit - 1 {
                *i = 0;
            } else {
                *i += 1;
                break;
            }
        }
        if button_index.iter().all(|i| *i == 0) {
            new_number_since_zero = false;
            button_index.push(0);
        }
        if !numbers_created.contains(&num) {
            new_number_since_zero = true;
            numbers_created.push(num);
        }
        if !new_number_since_zero && button_index.iter().all(|i| *i == limit) {
            has_loop_finished = true;
        }

        let value = numbers_created.iter().sum::<u32>();

        if value == 49995000 {
            has_loop_finished = true;
        }

        println!("{value:?}");
    }

    numbers_created
}
