use clap::{ArgAction, Command, arg, value_parser};
use log::{error, trace};
use std::env;

use calc_core as calc;

fn main() {
    let def_precision = format!("{}", calc::DEFAULT_PRECISION);

    let m = Command::new("Calculator written in Rust language")
        .args(&[
            arg!(--version ... "Show version info"),
            arg!(-v --verbose ... "Verbose output. Can be specified several times."),
            arg!(-a --"auto-conversation" ... "Automatic convert units").action(ArgAction::SetTrue),
            arg!(-d --"decimal-digits" <NUM> ... "Number of decimals in result.")
                .default_value(def_precision)
                .value_parser(value_parser!(u8)),
            arg!([expr] "Expression to calculate."),
        ])
        .get_matches();

    // Print version info and exit
    if m.get_count("version") != 0 {
        println!(
            "Git version: {}",
            option_env!("GIT_VERSION").unwrap_or("NA")
        );
        println!("Git hash: {}", option_env!("GIT_HASH").unwrap_or("NA"));
        println!(
            "Git commit date: {}",
            option_env!("GIT_COMMIT_DATE").unwrap_or("NA")
        );
        return;
    }

    let log_level = match m.get_count("verbose") {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };

    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level))
        .format_timestamp(None)
        .init();
    trace!("Args from parser: {:?}", m);

    let args: Vec<String> = env::args().collect();
    trace!("All args: {:?}", &args);

    let exp = match m.get_one::<String>("expr") {
        Some(e) => e,
        None => {
            println!("Please specify expression");
            return;
        }
    };

    let decimals = match m.try_get_one::<u8>("decimal-digits") {
        Ok(Some(d)) => *d,
        Ok(None) => {
            error!("cannot get number of decimals");
            return;
        }
        Err(err) => {
            error!("{:?}", err);
            return;
        }
    };

    let auto_convert = match m.try_get_one::<bool>("auto-conversation") {
        Ok(Some(d)) => *d,
        Ok(None) => {
            error!("cannot get auto conversation flag");
            return;
        }
        Err(err) => {
            error!("{:?}", err);
            return;
        }
    };

    match calc::calc(exp, decimals, auto_convert) {
        Ok(res) => println!("{}", res),
        Err(err) => error!("{}", err),
    };
}
