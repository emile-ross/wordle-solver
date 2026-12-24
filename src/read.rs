use std::fs;
use std::process::exit;

pub type WordList = Vec<[u8; 5]>;

use crate::lists;

pub fn get_filename(input_enum : lists::Lang)
{
    let directory = "./lists/";

    let name;
    match input_enum {
        lists::Lang::EnAllWords => name="en_all_words.txt",
        lists::Lang::EnCommonWords => name="en_com_words.txt",
        lists::Lang::EnNytWords => name="en_nyt_words.txt",
        lists::Lang::FrAllWords => name="fr_all_words.txt",
        lists::Lang::LaAllWords => name="la_all_words.txt",
        lists::Lang::LaCommonWords => name="la_com_words.txt",
        _=> {
            eprintln!("Error: invalid enum passed to get_filename()");
            exit(1);
        }
    };
    /* safe (rust) */
    let file_path : String = format!("{directory}/{name}");
    println!("file path: {file_path}");

    let input : String = fs::read_to_string(file_path).expect("Failed to read file \'{file_path}\'");
    println!("{}", input);
}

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

    let count = array.len();

    return (array, count);
}

