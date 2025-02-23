use pathsearch::find_executable_in_path;
use std::io::{self, Write};

fn main() {
    let valid_commands = ["type", "echo", "exit"];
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

        let head = filtered_input_list.get(0);
        let tail = filtered_input_list[1..].to_vec().join(" ");

        match head {
            Some(&"echo") => println!("{}", tail),
            Some(&"type") => {
                if valid_commands.contains(&tail.as_str()) {
                    println!("{} is a shell builtin", tail);
                } else if let Some(path) = find_executable_in_path(&tail) {
                    println!("{} is {}", tail, path.display());
                } else {
                    println!("{}: not found", tail);
                }
            }
            Some(&head) => println!("{}: command not found", head),
            _ => {
                println!("Enter a command");
            }
        }
    }
}
