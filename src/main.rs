use std::io::{self, Write};
use std::process::Command;

use crabsh::{change_directory, init_pwd};

fn main() {
    init_pwd();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        let mut parts = input.split_whitespace();
        let command = match parts.next() {
            Some(c) => c,
            None => continue,
        };
        let args: Vec<&str> = parts.collect();

        match command {
            "exit" => break,
            "cd" => if let Err(e) = change_directory(&args) {
                eprintln!("crabsh: cd: {e}");
            },
            _ => match Command::new(command).args(&args).spawn() {
                Ok(mut child) => {
                    if let Err(e) = child.wait() {
                        eprintln!("crabsh: failed to wait on {command}: {e}");
                    }
                },
                Err(e) => eprintln!("crabsh: {command}: {e}"),
            }
        }
    }
}
