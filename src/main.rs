use pathsearch::find_executable_in_path;
use std::env;
use std::io::{self, Write};
use std::process::Command;
enum InternalCommand {
    Type,
    Echo,
    Pwd,
    Exit,
    Executable,
}

impl From<&str> for InternalCommand {
    fn from(value: &str) -> Self {
        match value {
            "type" => InternalCommand::Type,
            "echo" => InternalCommand::Echo,
            "pwd" => InternalCommand::Pwd,
            "exit 0" => InternalCommand::Exit,
            _ => InternalCommand::Executable,
        }
    }
}

fn echo_prompt(message: &str) {
    println!("{}", message);
}

fn type_prompt(command_str: &str) {
    let command: InternalCommand = command_str.into();
    match command {
        InternalCommand::Echo
        | InternalCommand::Type
        | InternalCommand::Pwd
        | InternalCommand::Exit => {
            println!("{} is a shell builtin", command_str)
        }
        InternalCommand::Executable => {
            if let Some(path) = find_executable_in_path(&command_str) {
                println!("{} is {}", command_str, path.display());
            } else {
                println!("{}: not found", command_str);
            }
        }
    }
}

fn pwd_prompt() {
    match env::current_dir() {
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
    } else {
        println!("{}: not found", command);
    }
}

fn match_command(input: Vec<&str>) {
    if let Some(&command_str) = input.get(0) {
        let remaining = input[1..].to_vec().join(" ");
        let command: InternalCommand = command_str.into();
        match command {
            InternalCommand::Echo => echo_prompt(&remaining),
            InternalCommand::Type => type_prompt(&remaining),
            InternalCommand::Pwd => pwd_prompt(),
            InternalCommand::Exit => (),
            InternalCommand::Executable => executable_prompt(&command_str, &remaining),
        }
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
