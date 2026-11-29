//! `sikshyaa-check` validates a video folder before it is shipped. It lists
//! every file the app would skip or that looks like a mistake, using exactly
//! the same pattern language and scanner as the app.
//!
//! ```text
//! sikshyaa-check [-v] [--preset NAME | --pattern FILE] [FOLDER]
//! sikshyaa-check --test "FILE NAME" [--preset NAME | --pattern FILE]
//! sikshyaa-check --presets | --print-preset NAME
//! ```
//!
//! The folder defaults to `./DLC` and the pattern to the DLC preset. The
//! exit status is 1 if any file would be skipped and 2 on errors.

use std::path::PathBuf;
use std::process::ExitCode;

use sikshyaa_core::SikshyaaApp;
use sikshyaa_core::library::report::check_folder;
use sikshyaa_core::pattern::presets;

const USAGE: &str = "Usage:
  sikshyaa-check [-v] [--preset NAME | --pattern FILE] [FOLDER]
  sikshyaa-check --test \"FILE NAME\" [--preset NAME | --pattern FILE]
  sikshyaa-check --presets
  sikshyaa-check --print-preset NAME

Checks that every video in FOLDER (default ./DLC) is named the way the
pattern (default: the DLC preset) expects.

  -v, --verbose        also list every lesson that was found
  --preset NAME        use a built-in pattern (see --presets)
  --pattern FILE       use a pattern program from a file
  --test NAME          show what the pattern reads from one file name
  --presets            list the built-in patterns
  --print-preset NAME  print a built-in pattern, to start your own from
";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("error: {msg}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<u8, String> {
    let mut verbose = false;
    let mut pattern: Option<String> = None;
    let mut test: Option<String> = None;
    let mut folder: Vec<String> = Vec::new();
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        let mut value = |flag: &str| it.next().ok_or(format!("{flag} needs a value"));
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(0);
            }
            "-v" | "--verbose" => verbose = true,
            "--presets" => {
                for p in presets::ALL {
                    println!("{:<8} {}\n         {}", p.id, p.name, p.description);
                }
                return Ok(0);
            }
            "--print-preset" => {
                let id = value("--print-preset")?;
                let p = presets::find(&id).ok_or(format!("no preset called {id:?}"))?;
                print!("{}", p.pattern);
                return Ok(0);
            }
            "--preset" => {
                let id = value("--preset")?;
                let p = presets::find(&id).ok_or(format!("no preset called {id:?}"))?;
                pattern = Some(p.pattern.to_string());
            }
            "--pattern" => {
                let file = value("--pattern")?;
                pattern = Some(
                    std::fs::read_to_string(&file)
                        .map_err(|e| format!("cannot read {file:?}: {e}"))?,
                );
            }
            "--test" => test = Some(value("--test")?),
            flag if flag.starts_with('-') && flag.len() > 1 => {
                return Err(format!("unknown option {flag}"));
            }
            _ => folder.push(arg),
        }
    }
    let pattern = pattern.unwrap_or_else(|| presets::DLC.pattern.to_string());

    if let Some(name) = test {
        let result = SikshyaaApp::test_file_name(&pattern, &name)
            .map_err(|e| format!("the pattern does not compile: {e}"))?;
        return Ok(match (result.entry, result.message) {
            (Some(e), _) => {
                println!("class:         {}", e.class);
                println!("subject:       {}", e.subject);
                println!("syllabus:      {}", e.syllabus.as_str());
                println!("chapter:       {}", e.chapter);
                println!("chapter_title: {}", e.chapter_title);
                println!("lesson:        {}", e.lesson);
                println!("lesson_title:  {}", e.lesson_title);
                println!("teacher:       {}", e.teacher);
                for w in e.warnings {
                    println!("warning:       {w}");
                }
                0
            }
            (None, msg) => {
                println!("skipped: {}", msg.unwrap_or_default());
                1
            }
        });
    }

    // Tolerate unquoted paths with spaces.
    let folder = if folder.is_empty() {
        PathBuf::from("DLC")
    } else {
        PathBuf::from(folder.join(" "))
    };
    let outcome = check_folder(&folder, &pattern, verbose);
    if outcome.exit_code == 2 {
        eprint!("{}", outcome.output);
    } else {
        print!("{}", outcome.output);
    }
    Ok(outcome.exit_code as u8)
}
