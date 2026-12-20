use std::fs;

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

pub fn file_reading()
{
    let file_path = "./word_list_files/";
    let input: String = fs::read_to_string(file_path).unwrap();
    println!("{}", input);

    let input : ListLang = ListLang::en_all_words;

    match input {
        ListLang::en_all_words=> "en_all_words.txt",
        ListLang::en_common_words=> "en_com_words.txt",
        ListLang::en_nyt_words=> "en_nyt_words.txt",
        ListLang::fr_all_words=> "fr_all_words.txt",
        ListLang::la_all_words=> "la_all_words.txt",
        ListLang::la_common_words=> "la_com_words.txt"
    };
}
