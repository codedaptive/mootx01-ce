fn main() {
    std::process::exit(persistence_kit::run_python_surface(&mut std::io::stdin().lock(), &mut std::io::stdout().lock()))
}
