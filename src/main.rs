#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // Uncomment this block to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        // Wait for user input
        let stdin = io::stdin();
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();
        input = input.trim().to_string();
        if input.eq("exit 0") {
            return;
        }
        let mut input_list = input.split(' ').collect::<Vec<&str>>();
        input_list = input_list
            .iter()
            .filter(|&&s| !s.is_empty())
            .copied()
            .collect::<Vec<&str>>();
        match input_list.get(0) {
            Some(&"echo") => {
                let output = input_list[1..].to_vec().join(" ");
                println!("{}", output);
            }
            Some(&first_word) => {
                println!("{}: command not found", first_word);
            }
            _ => {
                println!("Enter a command");
            }
        }
    }
}
