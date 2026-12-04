use std::collections::HashMap;

enum Order {
    ASCENDING,
    DESCENDING,
}

fn count_items(input: &[usize]) -> HashMap<usize, usize> {
    let mut list: HashMap<usize, usize> = HashMap::new();

    for &item in input {
        *list.entry(item).or_insert(0) += 1;
    }

    list
}

fn sort_count(list: &HashMap<usize, usize>, order: Order) -> Vec<(usize, usize)> {
    let mut items: Vec<(usize, usize)> = list.iter().map(|(&idx, &count)| (idx, count)).collect();
    match order {
        Order::ASCENDING => items.sort_unstable_by(|a, b| a.1.cmp(&b.1)),
        Order::DESCENDING => items.sort_unstable_by(|a, b| b.1.cmp(&a.1)),
    }
    items
}

fn get_first_three(list: Vec<(usize, usize)>) -> Vec<usize> {
    list.into_iter().take(3).map(|(index, _)| index).collect()
}

fn multiply(list: &Vec<usize>) -> usize {
    list.iter().map(|&b| b).product()
}

pub fn part_one_calculation(input: &[usize]) -> usize {
    let count = count_items(input);
    let sorted = sort_count(&count, Order::DESCENDING);
    let top_3 = get_first_three(sorted);

    multiply(&top_3)
}
pub fn part_two_calculation(input: &[usize]) -> usize {
    let count = count_items(input);
    let sorted = sort_count(&count, Order::ASCENDING);
    let top_3 = get_first_three(sorted);

    multiply(&top_3)
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: [usize; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    #[test]
    fn part_one() {
        assert_eq!(part_one_calculation(&INPUT), 186276);
    }

    #[test]
    fn part_two() {
        assert_eq!(part_two_calculation(&INPUT), 193050);
    }
}
