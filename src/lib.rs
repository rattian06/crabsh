use std::{env, error::Error, io, path::PathBuf};

/// Implementation of the `cd` command.
pub fn change_directory(args: &Vec<&str>) -> Result<(), Box<dyn Error>> {
    let target = args.first().copied();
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
