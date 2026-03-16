use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Config {
    pub distro: String,
    pub arch: String,
    pub packages: Vec<String>,
}

pub fn parse_cli() -> Result<Config, Box<dyn std::error::Error>> {
    let mut distro = "bullseye".to_string();
    let mut arch = "amd64".to_string();
    let mut file: Option<String> = None;
    let mut packages = Vec::new();

    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--arch" => {
                arch = args.next().ok_or("missing value for --arch")?;
            }
            "--distro" => {
                distro = args.next().ok_or("missing value for --distro")?;
            }
            "--file" => {
                file = Some(args.next().ok_or("missing value for --file")?);
            }
            _ => {
                packages.push(arg);
                packages.extend(args);
                break;
            }
        }
    }

    if let Some(path) = file {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        packages = reader
            .lines()
            .filter_map(Result::ok)
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
    }

    if packages.is_empty() {
        return Err("no packages provided".into());
    }

    Ok(Config {
        distro,
        arch,
        packages,
    })
}
