pub fn factors(mut n: u64) -> Vec<u64> {
    let mut primes = Vec::<u64>::new();
    let mut prime = 2;
    let mut candidates = (3..).step_by(2);

    while n > 1 {
        while n.is_multiple_of(prime) {
            n /= prime;
            primes.push(prime);
        }
        prime = candidates.next().unwrap();
    }

    primes
}
