use advent_of_code_rust::days::day1::{part_one_calculation, part_two_calculation};

fn main() {
    let input = include_str!("../inputs/day1_ex1.txt");

    let input: Vec<usize> = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect();

    let part_one = part_one_calculation(&input);
    let part_two = part_two_calculation(&input);
    println!("part_one = {:?}", part_one);
    println!("part_two = {:?}", part_two);
}
