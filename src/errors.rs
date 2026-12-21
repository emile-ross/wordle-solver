pub fn duplicate_modes() {
    eprintln!("Error: invalid mode order");
    eprintln!("Two modes cannot be combined");
    list_modes();
}

pub fn list_modes() {
    eprintln!("Choose between parsing mode (search with criterias) or validate mode (check if a word exists)");
}
