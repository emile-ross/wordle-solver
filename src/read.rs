pub type WordList = Vec<[u8; 5]>;

use crate::check_pkg;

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

pub fn get_filepath(name : &'static str) -> String {
    /* TODO add function checking if installed */
    let directory;
    if check_pkg() {
        directory = "./lists";
    } else {
        directory = "/usr/lib/wordle-solver/";
    }

    format!("{directory}/{name}")
}
