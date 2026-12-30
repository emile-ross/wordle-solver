pub type WordList = Vec<[u8; 5]>;

pub fn read_words(filename: &str) -> (WordList, usize) {
    let array: WordList = std::fs::read_to_string(filename)
        .expect("Failed to read file")
        .lines()
        .filter(|line| line.len() == 5)
        .map(|line| {
            line.as_bytes()
                .try_into()
                .unwrap_or_else(|_| panic!("Invalid word: '{line}'"))
        })
        .collect();
    return (array.clone(), array.len());
}

pub fn get_filepath(package_installed : bool, name : &'static str) -> String {
    let directory;
    if package_installed {
        directory = "/usr/share/wordle-solver/word_list_files";
    } else {
        directory = "./lists";
    }
    format!("{directory}/{name}")
}
