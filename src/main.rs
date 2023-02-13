mod output;
use std::io::{self, Read, Write};
use std::{env, process::ExitCode};

const HELP:&str="route-letter [trace|legs|map] < route.txt\nStart facing north. Read comma-separated turns, e.g. R8,R4,R4,R8.\n";

fn run() -> Result<String, String> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "trace".into());
    if args.next().is_some() {
        return Err(HELP.into());
    }
    let render = match command.as_str() {
        "trace" => output::notes,
        "legs" => output::legs,
        "map" => output::map,
        "--help" | "-h" => return Ok(HELP.into()),
        _ => return Err(HELP.into()),
    };
    let mut input = String::new();
    io::stdin()
        .take(262_145)
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() > 262_144 {
        return Err("route file exceeds 256 KiB".into());
    }
    Ok(render(&route_letter::survey::survey(&input)?))
}

fn main() -> ExitCode {
    match run() {
        Ok(output) => match io::stdout().lock().write_all(output.as_bytes()) {
            Err(e) if e.kind() != io::ErrorKind::BrokenPipe => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
            _ => ExitCode::SUCCESS,
        },
        Err(e) => {
            eprintln!("route-letter: {e}");
            ExitCode::from(2)
        }
    }
}
