pub fn sum_of_multiples(limit: u32, factors: &[u32]) -> u32 {
    (1..limit)
        .filter(|x| factors.iter().any(|d| *d != 0 && x.is_multiple_of(*d)))
        .sum()
}
