use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").expect("fichier d'entrée introuvable");

    println!("Partie 1 : {}", part1(&input));
    println!("Partie 2 : {}", part2(&input));
}

fn part1(input: &str) -> usize {
    0
}

fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    // Collez ici l'exemple de l'énoncé
    const EXAMPLE: &str = "\
    
    ";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    // #[test]
    // fn test_part2() {
    //     assert_eq!(part2(EXAMPLE), 193050);
    // }
}
