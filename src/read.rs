use std::env;
use std::fs;

fn match_filename(language: String)
{
    /* attempt to match the filename with the language */
}

pub fn file_reading()
{
    let file_path = "./word_list_files/";
    let input: String = fs::read_to_string(file_path).unwrap();
    println!("{}", input);

    let input : String = "hi".to_string();

    match input.as_str() {
        ListLang=> "en_all_words.txt",
        ListLang=> "en_com_words.txt",
        ListLang=> "en_nyt_words.txt",
        ListLang=> "fr_all_words.txt",
        ListLang=> "la_all_words.txt",
        ListLang=> "la_com_words.txt",
    }
}
