pub fn recite(start_bottles: u32, take_down: u32) -> String {
    if take_down == 0 {
        return String::new();
    }

    let mut ret = String::new();
    ret.push_str(&generate_first_lines(start_bottles));
    ret.push_str("And if one green bottle should accidentally fall,\n");
    ret.push_str(&generate_last_line(start_bottles - 1));

    if take_down > 0 {
        ret.push('\n');
    }

    ret.push_str(&recite(start_bottles - 1, take_down - 1));

    ret
}

fn generate_first_lines(num: u32) -> String {
    let num_str = get_num_string(num);
    let bottle_str = if num == 1 { "bottle" } else { "bottles" };
    format!(
        "{num_str} green {bottle_str} hanging on the wall,\n\
        {num_str} green {bottle_str} hanging on the wall,\n"
    )
}

fn generate_last_line(num: u32) -> String {
    let num_str = get_num_string(num).to_ascii_lowercase();
    let bottle_str = if num == 1 { "bottle" } else { "bottles" };

    format!("There'll be {num_str} green {bottle_str} hanging on the wall.\n")
}

fn get_num_string(num: u32) -> String {
    match num {
        0 => "No".to_string(),
        1 => "One".to_string(),
        2 => "Two".to_string(),
        3 => "Three".to_string(),
        4 => "Four".to_string(),
        5 => "Five".to_string(),
        6 => "Six".to_string(),
        7 => "Seven".to_string(),
        8 => "Eight".to_string(),
        9 => "Nine".to_string(),
        10 => "Ten".to_string(),
        _ => panic!(),
    }
}
