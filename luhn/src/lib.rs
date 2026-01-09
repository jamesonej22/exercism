/// Check a Luhn checksum.
pub fn is_valid(code: &str) -> bool {
    code.chars()
        .rev()
        .filter(|c| !c.is_whitespace())
        .try_fold((0, 0u32), |(sum, count), val| {
            val.to_digit(10)
                .map(|num| {
                    if count.is_multiple_of(2) {
                        num
                    } else {
                        2 * num
                    }
                })
                .map(|num| if num > 9 { num - 9 } else { num })
                .map(|num| (num + sum, count + 1))
        })
        .is_some_and(|(sum, count)| sum.is_multiple_of(10) && count > 1)
}
