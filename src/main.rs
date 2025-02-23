#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let stdin = io::stdin();
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();
        input = input.trim().to_string();
        if input.eq("exit 0") {
            return;
        }
        let input_list = input.split(' ').collect::<Vec<&str>>();
        let filtered_input_list = input_list
            .iter()
            .filter(|&&s| !s.is_empty())
            .copied()
            .collect::<Vec<&str>>();

        let valid_commands = ["type", "echo", "exit"];
        match filtered_input_list.get(0) {
            Some(&"echo") => {
                let output = filtered_input_list[1..].to_vec().join(" ");
                println!("{}", output);
            }
            Some(&"type") => {
                let output = filtered_input_list[1..].to_vec().join(" ");
                if valid_commands.contains(&output.as_str()) {
                    println!("{}: is a shell builtin", output);
                } else {
                    println!("{}: not found", output);
                }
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
