use std::env;
use std::error::Error;
use std::fs;
use std::process;

use minigrep;

pub struct Config {
    file_path: String,
    query: String,
    ignore_case: bool,
}

impl Config {
    pub fn new(args: Vec<String>) -> Result<Config, String> {
        let mut cur_pos: usize = 0;
        let mut ignore_case = env::var("IGNORE_CASE").is_ok();

        let mut file_path: Option<String> = None;
        let mut query: Option<String> = None;

        for slot in 1..args.len() {
            let arg = args.get(slot).unwrap();
            if arg == "--ignore-case" {
                ignore_case = true;
            } else {
                if cur_pos == 0 {
                    file_path = Some(arg.clone());
                } else if cur_pos == 1 {
                    query = Some(arg.clone());
                } else {
                    return Err(format!("unexpected arg: {arg}"));
                }
                cur_pos += 1;
            }
        }
        return Ok(Config {
            file_path: file_path.ok_or("file_path was not set")?,
            query: query.ok_or("query was not set")?,
            ignore_case,
        });
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let content = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        minigrep::search_case_insenstive(&config.query, &content)
    } else {
        minigrep::search_case_senstive(&config.query, &content)
    };

    for result in results {
        println!("{result}");
    }
    return Ok(());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let grep_args = Config::new(args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });
    if let Err(e) = run(grep_args) {
        eprintln!("minigrep failed: {e}");
        process::exit(1);
    }
}
