pub mod days;
pub enum AdventDay {
    ONE,
    TWO,
}

pub fn load_input(day: AdventDay) -> &'static str {
    match day {
        AdventDay::ONE => include_str!("../inputs/day1_ex1.txt").trim(),
        AdventDay::TWO => include_str!("../inputs/day2.txt").trim(),
    }
}
