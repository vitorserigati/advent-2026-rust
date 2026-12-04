use advent_2026_rust::days::day1::{part_one_calculation, part_two_calculation};
use advent_2026_rust::{AdventDay, load_input};

fn main() {
    let input = load_input(AdventDay::ONE);

    let input: Vec<usize> = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect();

    let part_one = part_one_calculation(&input);
    let part_two = part_two_calculation(&input);
    println!("part_one = {:?}", part_one);
    println!("part_two = {:?}", part_two);
}
