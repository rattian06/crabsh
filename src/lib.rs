use std::{env, error::Error, io, path::PathBuf};

/// Implementation of the `cd` command.
pub fn change_directory(args: &[String]) -> Result<(), Box<dyn Error>> {
    let target = args.first().map(String::as_str);
    let path = match target {
        Some(p) => match p {
            "-" => PathBuf::from(env::var("OLDPWD")?),
            "~" => get_home_dir()?,
            _ => PathBuf::from(p),
        },
        None => get_home_dir()?,
    };

    if let Ok(cwd) = env::current_dir() {
        if path == cwd {
            return Ok(());
        } else {
            unsafe {env::set_var("OLDPWD", cwd)};
        }
    }

    env::set_current_dir(&path)?;
    unsafe {env::set_var("PWD", &path)};

    Ok(())
}

/// Returns the home directory, or a not found error.
fn get_home_dir() -> Result<PathBuf, io::Error> {
    env::home_dir().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "home directory not found")
    })
}

/// Sets the `PWD` and `OLDPWD` environment variables.
pub fn init_pwd() {
    let Ok(current_dir) = env::current_dir() else {return};
    unsafe {
        env::set_var("PWD", &current_dir);
        env::set_var("OLDPWD", &current_dir);
    };
}

/// Splits user input into tokens; the command and its arguments.
pub fn split_input(input: &str) -> Vec<String> {
    let mut output: Vec<String> = vec![];
    let mut temp = String::new();
    let mut in_token = false;
    let mut quote: Option<char> = None;

    for char in input.chars() {
        match char {
            '"' | '\'' => {
                if let Some(q) = quote {
                    if q == char {
                        quote = None;
                    } else {
                        temp.push(char)
                    }
                } else {
                    quote = Some(char);
                    in_token = true;
                }
            },
            c if c.is_whitespace() && quote.is_none() => {
                if in_token {
                    output.push(std::mem::take(&mut temp));
                    in_token = false;
                }
            },
            _ => {
                temp.push(char);
                in_token = true;
            },
        }
    }

    if in_token {
        output.push(temp);
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_input() {
        let input = "Hello 'World!' \" \" \"\"    \"It's me.\"  ''";
        let parts = split_input(input);
        assert_eq!(parts, ["Hello", "World!", " ", "", "It's me.", ""])
    }
}
