use std::collections::HashSet;

fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").expect("fichier d'entrée introuvable");

    println!("Partie 1 : {}", part1(&input));
    println!("Partie 2 : {}", part2(&input));
}

fn part1(input: &str) -> usize {
    const ORDER: &str = "roygbvroygbv";
    let mut distance: usize = 0;
    let mut current_pos: char = 'r';
    for next_pos in input.chars() {
        let idx1 = ORDER.find(current_pos).unwrap();
        let idx2 = ORDER[idx1 + 1..].find(next_pos).unwrap();
        current_pos = next_pos;
        distance += idx2 + 1;
    }
    distance
}

fn elve_reorder(input: &str) -> String {
    let elve_order = input;
    let mut new_elve_order = String::new();
    const ORDER: &str = "roygbvroygbv";
    let mut seen = HashSet::new();
    let mut unique: String = elve_order.chars().filter(|c| seen.insert(*c)).collect();
    let mut current_pos: char = 'r';
    while !unique.is_empty() {
        let idx1 = ORDER.find(current_pos).unwrap();
        for i in (1..=6).rev() {
            let letter = ORDER.chars().nth(idx1 + i).unwrap();
            if let Some(unique_index) = unique.find(letter) {
                new_elve_order.push(letter);
                current_pos = letter;
                unique.remove(unique_index);
                break;
            }
        }
    }
    // println!("New ORDER letter {}", new_elve_order);
    let mut sorted: Vec<char> = elve_order.chars().collect();
    sorted.sort_by_key(|c| new_elve_order.find(*c).unwrap());
    sorted.into_iter().collect()
}

fn part2(input: &str) -> usize {
    const ORDER: &str = "roygbvroygbv";
    // let mut elve_order = "roygbvroygbv".to_string();
    let mut distance: usize = 0;
    let mut current_pos: char = 'r';
    let new_elve_order = elve_reorder(input);
    for next_pos in new_elve_order.chars() {
        let idx1 = ORDER.find(current_pos).unwrap();
        let idx2 = ORDER[idx1 + 1..].find(next_pos).unwrap();
        current_pos = next_pos;
        distance += idx2 + 1;
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
