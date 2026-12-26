//! Minimal command-line interface for the Arcsoft Totalmedia Theatre 6 Platinum helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Arcsoft Totalmedia Theatre 6 Platinum v2.4.7 - Windows helper\n\
     \n\
     USAGE:\n\
         arcsoft-totalmedia-theatre-6-platinum-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Arcsoft Totalmedia Theatre 6 Platinum\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Arcsoft Totalmedia Theatre 6 Platinum and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
