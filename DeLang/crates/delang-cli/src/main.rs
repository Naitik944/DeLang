use std::env;
use std::path::Path;
use std::process::ExitCode;

fn print_help() {
    println!(
        "DeLang {}\n\
         AI-assisted, Rust-powered programming language\n\n\
         Usage:\n\
           delang --help\n\
           delang --version\n\
           delang check <file.dela>\n\n\
         Note: this is an early development prototype.",
        env!("CARGO_PKG_VERSION")
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    match args.as_slice() {
        [] => {
            print_help();
            ExitCode::SUCCESS
        }
        [flag] if flag == "--help" || flag == "-h" => {
            print_help();
            ExitCode::SUCCESS
        }
        [flag] if flag == "--version" || flag == "-V" => {
            println!("delang {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        [command, file] if command == "check" => {
            match delang_compiler::check_source_file(Path::new(file)) {
                Ok(()) => {
                    println!("{}: source file can be read (prototype check only)", file);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("error: invalid command or arguments\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}
