pub fn egg_count(display_value: u32) -> usize {
    if display_value == 0 {
        return 0;
    }

    let num_bits = display_value.ilog2() + 1;
    (0..num_bits)
        .map(|n| ((display_value >> n) & 1) as usize)
        .sum()
}
