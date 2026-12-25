use sddia_invoke::{ports, run_cli};

fn main() {
    ports::boot_aduana_ports();
    let args: Vec<String> = std::env::args().collect();
    let code = run_cli(&args);
    std::process::exit(code);
}