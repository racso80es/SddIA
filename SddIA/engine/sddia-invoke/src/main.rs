use sddia_invoke::run_cli;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let code = run_cli(&args);
    std::process::exit(code);
}