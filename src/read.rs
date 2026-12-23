use std::fs;
use std::process::exit;

pub type WordList = Vec<[u8; 5]>;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ListLang {
    EnAllWords,
    EnCommonWords,
    EnNytWords,
    FrAllWords,
    LaAllWords,
    LaCommonWords,
    UndefinedList
}

pub fn get_filename(input_enum : ListLang)
{
    let directory = "./lists/";

    let name;
    match input_enum {
        ListLang::EnAllWords => name="en_all_words.txt",
        ListLang::EnCommonWords => name="en_com_words.txt",
        ListLang::EnNytWords => name="en_nyt_words.txt",
        ListLang::FrAllWords => name="fr_all_words.txt",
        ListLang::LaAllWords => name="la_all_words.txt",
        ListLang::LaCommonWords => name="la_com_words.txt",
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

pub fn convert_to_lang(src_language: &String) -> ListLang
{
    /* attempt to match the filename with the language */
    println!("{src_language}");

    let mut ret : ListLang = ListLang::UndefinedList;
    let language : String = src_language.to_lowercase().to_string();

    match language.as_str() {
        "en-all" | "en" | "all" => ret=ListLang::EnAllWords,
        "en-com" | "en-common" | "common" => ret=ListLang::EnCommonWords,
        "en-nyt" | "nyt" => ret=ListLang::EnNytWords,
        "fr-all" | "fr" => ret=ListLang::FrAllWords,
        "la-all" | "latin-all" | "la" | "latin" => ret=ListLang::LaAllWords,
        "la-com" | "la-common" | "latin-common" => ret=ListLang::LaCommonWords,
        &_=> {
            eprintln!("Error: convert_to_lang() unknown language specifier");
        }
    }
    return ret;
}

pub fn vec_to_string(word : [u8; 5]) -> String
{
    return std::str::from_utf8(&word).unwrap().to_owned();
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

pub fn print_results(list : WordList, word_count : usize) {

    /* TODO: add displayed_max */
    let max_display_items : usize = 100;
    let mut display_got_capped : bool = false;
    /* get total count as parameter */

    for (i, word) in list.iter().enumerate() {
        if i % 5 == 0 {
            print!("\n");
        }

        if i > max_display_items {
            display_got_capped = true;
            break;
        }

        /* TODO implement element cap */
        print!("{} ", vec_to_string(*word));

        if i > word_count {
            eprintln!("The total count is lower than the number of words in the word list");
        }
    }

    println!();
    if display_got_capped {
        println!("The words got capped at {max_display_items}");
        todo!("This message hasn't yet been implemented");
        /* TODO implement flag for disabling the element limit */
        // println!("Set the value higher or disable display cap using the {} flag", "[TODO]");
    }
}
