use std::fs;
use std::process::exit;

enum ListLang {
    en_all_words,
    en_common_words,
    en_nyt_words,
    fr_all_words,
    la_all_words,
    la_common_words
}

fn match_filename(language: String)
{
    /* attempt to match the filename with the language */
}

pub fn get_file_path()
{
    let file_path = "./word_list_files/";
    let input: String = fs::read_to_string(file_path).unwrap();
    println!("{}", input);

    let input : ListLang = ListLang::en_all_words;

    match input {
        ListLang::en_all_words=> name="en_all_words.txt",
        ListLang::en_common_words=> name="en_com_words.txt",
        ListLang::en_nyt_words=> name="en_nyt_words.txt",
        ListLang::fr_all_words=> name="fr_all_words.txt",
        ListLang::la_all_words=> name="la_all_words.txt",
        ListLang::la_common_words=> name="la_com_words.txt",
        _=> {
            eprintln!("Error: invalid enum passed to get_file_path()");
            exit(1);
        }
    };
    println!("{}", name);
}
