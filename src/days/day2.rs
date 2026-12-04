pub const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn calculate_steps(input: &str) -> usize {
    let mut steps = 0;

    let mut road = WAYPOINTS.iter().cycle();
    let mut current = road.next().unwrap();

    for command in input.chars() {
        if command == *current {
            steps += 1;
            current = road.next().unwrap();
        }

        while command != *current {
            steps += 1;
            current = road.next().unwrap();
        }

    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_examples() {
        assert_eq!(calculate_steps("obbvb"), 16);
        assert_eq!(calculate_steps("roygbv"), 11);
        assert_eq!(calculate_steps("vbgyor"), 30);
        assert_eq!(calculate_steps("vvvvvv"), 35);
    }
}
