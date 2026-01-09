fn get_character(garden: &[&str], row: usize, col: usize) -> char {
    match garden[row].as_bytes()[col] {
        b'*' => '*',
        _ => {
            let last_row = garden.len() - 1;
            let last_col = garden[row].len() - 1;
            match (row.saturating_sub(1)..=(row + 1).min(last_row))
                .flat_map(|new_row| {
                    (col.saturating_sub(1)..=(col + 1).min(last_col))
                        .map(move |new_col| (new_row, new_col))
                })
                .filter(|&(r, c)| garden[r].as_bytes()[c] == b'*')
                .count()
            {
                0 => ' ',
                count => char::from_digit(count as u32, 10).unwrap(),
            }
        }
    }
}

pub fn annotate(garden: &[&str]) -> Vec<String> {
    (0..garden.len())
        .map(|r| {
            (0..garden[r].len())
                .map(|c| get_character(garden, r, c))
                .collect()
        })
        .collect()
}
