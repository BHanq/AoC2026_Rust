use std::cmp::Reverse;
use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").expect("fichier d'entrée introuvable");

    println!("Partie 1 : {}", part1(&input));
    println!("Partie 2 : {}", part2(&input));
}

fn mult_id(input: &str, croissant: bool) -> usize {
    let mut items: HashMap<String, u32> = HashMap::new();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        *items.entry(line.trim().to_string()).or_insert(0) += 1;
    }

    let mut v: Vec<_> = items.iter().collect();
    v.sort_by_key(|&(_, value)| Reverse(*value));
    if croissant {
        v.sort_by_key(|&(_, value)| *value);
    }
    let mut c: usize = 1;
    for (id, _nb) in v.iter().take(3) {
        // println!("{id} : {nb}");
        c *= id
            .trim()
            .parse::<usize>()
            .expect("l'id n'est pas un nombre valide");
    }
    c //Return is not needed in Rust
}

fn part1(input: &str) -> usize {
    mult_id(input, false)
}

fn part2(input: &str) -> usize {
    mult_id(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Collez ici l'exemple de l'énoncé
    const EXAMPLE: &str = "\
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
