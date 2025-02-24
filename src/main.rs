use pathsearch::find_executable_in_path;
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

enum InternalCommand {
    Type,
    Echo,
    Pwd,
    Exit,
    Cd,
    Executable,
}

enum PathType {
    Absolute,
    Relative,
    Home,
}

impl From<&PathBuf> for PathType {
    fn from(value: &PathBuf) -> Self {
        if value.as_os_str() == "~" {
            PathType::Home
        } else if value.is_absolute() {
            PathType::Absolute
        } else if value.is_relative() {
            PathType::Relative
        } else {
            panic!("Invalid Type");
        }
    }
}

impl From<&str> for InternalCommand {
    fn from(value: &str) -> Self {
        match value {
            "type" => InternalCommand::Type,
            "echo" => InternalCommand::Echo,
            "pwd" => InternalCommand::Pwd,
            "cd" => InternalCommand::Cd,
            "exit" => InternalCommand::Exit,
            _ => InternalCommand::Executable,
        }
    }
}

fn get_current_dri() -> String {
    match env::current_dir() {
        Ok(dir) => dir.display().to_string(),
        Err(_) => panic!("Couldn't find the path"),
    }
}

fn set_current_dri(dri_path: &PathBuf) {
    if env::set_current_dir(dri_path).is_err() {
        println!("cd: {}: No such file or directory", dri_path.display());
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
        | InternalCommand::Cd
        | InternalCommand::Exit => {
            println!("{} is a shell builtin", command_str)
        }
        InternalCommand::Executable => {
            // if command_str == "my_exe" {
            //     println!("command str is {}", command_str);
            // }
            if let Some(path) = find_executable_in_path(command_str) {
                println!("{} is {}", command_str, path.display());
            } else {
                println!("{}: not found", command_str);
            }
        }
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
fn pwd_prompt() {
    println!("{}", get_current_dri())
}

fn cd_relative_prompt(path: &PathBuf) {
    let mut path_str = path.display().to_string();
    if path_str.starts_with("./") {
        path_str = path_str.strip_prefix(".").unwrap().to_string();
    } else {
        path_str = String::from("/") + &path_str;
    }
    let current_path = get_current_dri();
    let final_path_str = current_path + &path_str;
    cd_absolute_prompt(&PathBuf::from(final_path_str));
}

fn cd_absolute_prompt(path: &PathBuf) {
    if path.is_dir() {
        set_current_dri(path);
    } else {
        println!("cd: {}: No such file or directory", path.display());
    }
}

fn cd_home_prompt() {
    if let Ok(home) = env::var("HOME") {
        set_current_dri(&PathBuf::from(home));
    }
}

fn cd_prompt(path_str: &str) {
    let path = PathBuf::from(path_str);
    let path_type: PathType = (&path).into();
    match path_type {
        PathType::Absolute => cd_absolute_prompt(&path),
        PathType::Relative => cd_relative_prompt(&path),
        PathType::Home => cd_home_prompt(),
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
            InternalCommand::Cd => cd_prompt(&remaining),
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
