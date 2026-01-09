pub fn collatz(mut n: u64) -> Option<u64> {
    for i in 0.. {
        match n {
            0 => break,
            1 => return Some(i),
            even if even.is_multiple_of(2) => n /= 2,
            _ => n = 3 * n + 1,
        }
    }

    None
}
