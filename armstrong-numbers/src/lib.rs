pub fn is_armstrong_number(num: u32) -> bool {
    if num == 0 {
        return true;
    }

    let num_digits = num.ilog10() + 1;
    num == (0..num_digits)
        .map(|n| (num / 10_u32.pow(n) % 10).pow(num_digits))
        .sum()
}
