use std::env;
use std::fs;

fn match_filename(language: String)
{
    /* attempt to match the filename with the language */
}

fn file_reading()
{
    let file_path = "./word_list_files/";
    let input: String = fs::read_to_string(file_path).unwrap();
    println!("{}", input);

    let files : Vec<String> = [
        "en_all_words.txt".to_string(),
        "en_com_words.txt".to_string(),
        "en_nyt_words.txt".to_string(),
        "fr_all_words.txt".to_string(),
        "la_all_words.txt".to_string(),
        "la_com_words.txt".to_string()
    ].to_vec();
}
