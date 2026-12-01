use std::{env, fs, process::ExitCode};

const YEAR: u16 = 2026;

fn main() -> ExitCode {
    match fetch_input() {
        Ok(path) => {
            println!("Saved input to {path}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn fetch_input() -> Result<String, String> {
    let day = parse_day()?;
    let session = env::var("AOC_SESSION").map_err(|_| "AOC_SESSION env var not set.")?;

    let mut response = ureq::get(format!("https://adventofcode.com/{YEAR}/day/{day}/input"))
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", "aoc2026-fetch-input (github.com/olsonjb/AoC2026)")
        .config()
        .http_status_as_error(false)
        .build()
        .call()
        .map_err(|error| format!("request failed: {error}"))?;

    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|error| format!("could not read response: {error}"))?;

    if !response.status().is_success() {
        let excerpt: String = body.chars().take(300).collect();
        return Err(format!("request failed: {}\n{excerpt}", response.status()));
    }

    let path = format!("inputs/day{day:02}.txt");
    fs::create_dir_all("inputs")
        .and_then(|()| fs::write(&path, body.trim_end()))
        .map_err(|error| format!("could not write {path}: {error}"))?;

    Ok(path)
}

fn parse_day() -> Result<u8, String> {
    let argument = env::args()
        .nth(1)
        .ok_or("missing day argument. Usage: fetch_input <day>")?;

    argument
        .parse()
        .ok()
        .filter(|day| (1..=25).contains(day))
        .ok_or_else(|| "day must be an integer 1-25.".to_string())
}
