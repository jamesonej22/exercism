pub fn nth(n: u32) -> u32 {
    let mut primes = Vec::<u32>::with_capacity(n as usize);

    (2..)
        .filter(|candidate: &u32| {
            if !primes.iter().any(|i| candidate.is_multiple_of(*i)) {
                primes.push(*candidate);
                true
            } else {
                false
            }
        })
        .nth(n as usize)
        .unwrap()
}
