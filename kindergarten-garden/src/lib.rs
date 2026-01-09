pub const STUDENTS: [&str; 12] = [
    "Alice", "Bob", "Charlie", "David", "Eve", "Fred", "Ginny", "Harriet", "Ileana", "Joseph",
    "Kincaid", "Larry",
];

pub fn plants(diagram: &str, student: &str) -> Vec<&'static str> {
    diagram
        .lines()
        .flat_map(|line| {
            let starting_index = STUDENTS.iter().position(|&s| s == student).unwrap() * 2;
            line.chars().skip(starting_index).take(2).map(|c| match c {
                'G' => "grass",
                'C' => "clover",
                'V' => "violets",
                'R' => "radishes",
                _ => unreachable!(),
            })
        })
        .collect()
}
