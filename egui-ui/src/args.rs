/**
 * The logic of parser is based on <https://github.com/AtkinsSJ/downtime/blob/main/src/main.rs>
 */
use std::env;
use std::process;

use crate::helpers;

fn print_usage(program_name: &str) {
    println!("Usage:");
    println!("  {program_name} [options]");
    println!();
    println!("Options:");
    println!("  -v, --verbose     verbose log output");
    println!("  -h, --help        display this help and exit");
    println!("  --version         show version info");
}

fn print_version() {
    println!("Version: {}", option_env!("GIT_VERSION").unwrap_or("NA"));
    println!("Git hash: {}", option_env!("GIT_HASH").unwrap_or("NA"));
    println!("Build date: {}", helpers::get_build_time());
}

#[allow(unused)]
fn take_value(i: &mut usize, args: &[String], flag: &str) -> String {
    *i += 1;
    if *i >= args.len() {
        eprintln!("option `{flag}` requires a value");
        process::exit(1);
    }
    args[*i].clone()
}

pub struct Args {
    help: bool,
    version: bool,

    pub verbose: bool,
}

impl Args {
    pub fn new() -> Option<Self> {
        let mut a = Args {
            help: false,
            verbose: false,
            version: false,
        };

        let args: Vec<String> = env::args().collect();
        let program_name = args[0].clone();
        let mut i = 1;
        while i < args.len() {
            let arg = args[i].clone();
            if let Some(rest) = arg.strip_prefix("--") {
                if let Some((k, _v)) = rest.split_once('=') {
                    match k {
                        "help" | "verbose" | "version" => {
                            println!("`--{k}` does not take an argument");
                            print_usage(&program_name);
                            process::exit(1);
                        }
                        _ => {
                            println!("Unrecognized option `--{k}`");
                            print_usage(&program_name);
                            process::exit(1);
                        }
                    }
                } else {
                    match rest {
                        "help" => a.help = true,
                        "verbose" => a.verbose = true,
                        "version" => a.version = true,
                        _ => {
                            println!("Unrecognized option `--{rest}`");
                            print_usage(&program_name);
                            process::exit(1);
                        }
                    }
                }
            } else if let Some(rest) = arg.strip_prefix("-") {
                let chars: Vec<char> = rest.chars().collect();
                let mut j = 0;
                while j < chars.len() {
                    match chars[j] {
                        'h' => a.help = true,
                        'v' => a.verbose = true,
                        c => {
                            println!("Unrecognized option `-{c}`");
                            print_usage(&program_name);
                            process::exit(1);
                        }
                    }
                    j += 1;
                }
            } else {
                println!("Unrecognized argument `{arg}`");
                print_usage(&program_name);
                process::exit(1);
            }
            i += 1;
        }

        if a.version {
            print_version();
            return None;
        }

        if a.help {
            print_usage(&program_name);
            return None;
        }

        Some(a)
    }
}
