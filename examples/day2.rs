use advent_2026_rust::days::day2::calculate_steps;
use advent_2026_rust::{AdventDay, load_input};

fn main() {
    let input = load_input(AdventDay::TWO);
    println!("steps: {}", calculate_steps(&input));
}
