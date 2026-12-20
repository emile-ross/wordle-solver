use std::fs;
use std::process::exit;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum ListLang {
    EnAllWords,
    EnCommonWords,
    EnNytWords,
    FrAllWords,
    LaAllWords,
    LaCommonWords
}

fn match_filename(input_enum : ListLang )
{
    let file_path = "./word_list_files/";
    let input : String = fs::read_to_string(file_path).unwrap();
    println!("{}", input);

    let name;
    match input_enum {
        ListLang::EnAllWords => name="en_all_words.txt",
        ListLang::EnCommonWords => name="en_com_words.txt",
        ListLang::EnNytWords => name="en_nyt_words.txt",
        ListLang::FrAllWords => name="fr_all_words.txt",
        ListLang::LaAllWords => name="la_all_words.txt",
        ListLang::LaCommonWords => name="la_com_words.txt",
        _=> {
            eprintln!("Error: invalid enum passed to get_file_path()");
            exit(1);
        }
    };
    /* safe (rust) */
    println!("{}", name);
}

pub fn convert_to_lang(language: &String)
{
    /* attempt to match the filename with the language */
    println!("{}", language);
    let ret : ListLang;
    language.to_lowercase();

    println!("{}", language);

    match language.as_str() {
        "en-all" | "en" => ret=ListLang::EnAllWords,
        "en-com" | "en-common" | "common" => ret=ListLang::EnCommonWords,
        "en-nyt" | "nyt" => ret=ListLang::EnNytWords,
        "fr-all" | "fr" => ret=ListLang::FrAllWords,
        "la-all" | "latin-all" | "la" | "latin"=> ret=ListLang::LaAllWords,
        "la-com" | "la-common"=> ret=ListLang::LaCommonWords,
        &_=> {
            eprintln!("Error: convert_to_lang() unknown language specifier");
            exit(1);
        }
    }
}
