use pathsearch::find_executable_in_path;
use std::env;
use std::io::{self, Write};
use std::process::Command;
const VALID_COMMANDS: [&str; 3] = ["type", "echo", "exit"];

fn echo_prompt(message: &str) {
    println!("{}", message);
}

fn type_prompt(command: &str) {
    if VALID_COMMANDS.contains(&command) {
        println!("{} is a shell builtin", command);
    } else if let Some(path) = find_executable_in_path(&command) {
        println!("{} is {}", command, path.display());
    } else {
        println!("{}: not found", command);
    }
}

fn pwd_prompt() {
    match env::current_exe() {
        Ok(exe_path) => println!("{}", exe_path.display()),
        Err(_) => println!("couldn't find the path"),
    }
}

fn executable_prompt(command: &str, argument_str: &str) {
    if let Some(_path) = find_executable_in_path(&command) {
        let arguments = argument_str.split_whitespace().collect::<Vec<_>>();
        let output = Command::new(command)
            .args(&arguments)
            .output()
            .expect("Failed to execute the command");
        let output_string = String::from_utf8_lossy(output.stdout.as_slice());
        for line in output_string.lines() {
            println!("{}", line);
        }
        // println!(
        //     "Program was passed {} args (including program name).",
        //     arguments.len() + 1
        // );
        // println!("Arg #0 (program name): {}", command);
        // for (index, argument) in arguments.iter().enumerate() {
        //     println!("Arg #{}: {}", index + 1, argument);
        // }
    } else {
        println!("{}: not found", command);
    }
}

fn invalid_prompt(command: &str) {
    println!("{}: command not found", command);
}

fn match_command(input: Vec<&str>) {
    let command = input.get(0);
    let remaining = input[1..].to_vec().join(" ");

    match command {
        Some(&"echo") => echo_prompt(&remaining),
        Some(&"type") => type_prompt(&remaining),
        Some(&"pwd") => pwd_prompt(),
        Some(&head) => executable_prompt(&head, &remaining),
        _ => invalid_prompt(&remaining),
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let stdin = io::stdin();
        let mut input = String::new();
        stdin.read_line(&mut input).unwrap();
        input = input.trim().to_string();
        let input_list = input.split_whitespace().collect();
        if input.eq("exit 0") {
            return;
        }
        match_command(input_list);
    }
}
