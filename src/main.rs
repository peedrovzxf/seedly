mod ansi;
mod config;

fn main() {
    println!(
        "{}{} - a simple CLI tool for bootstrapping projects from templates",
        ansi::ANSI::gradient("seedly", (0, 0, 0), (0, 255, 0)),
        ansi::ANSI::reset()
    );
}
