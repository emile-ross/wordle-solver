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

fn match_filename(language: String)
{
    /* attempt to match the filename with the language */
    println!("{}", language);
}

fn get_file_path(input_enum : ListLang )
{
    // let input : ListLang = ListLang::EnAllWords;

    let file_path = "./word_list_files/";
    let input: String = fs::read_to_string(file_path).unwrap();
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
