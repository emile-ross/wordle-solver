use crate::read;
use crate::validate;

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Lang {
    EnAllWords,
    EnCommonWords,
    EnNytWords,
    FrAllWords,
    LaAllWords,
    LaCommonWords
}

pub fn _print_results(list : read::WordList, word_count : usize) {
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
        print!("{} ", validate::vec_to_word(*word));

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

pub fn convert_to_lang(src_language: &String) -> Option<Lang>
{
    /* attempt to match the filename with the language */
    let language : String = src_language.to_lowercase().to_string();

    match language.as_str() {
        "en-all" | "en" | "all" => Some(Lang::EnAllWords),
        "en-com" | "en-common" | "common" => Some(Lang::EnCommonWords),
        "en-nyt" | "nyt" => Some(Lang::EnNytWords),
        "fr-all" | "fr" => Some(Lang::FrAllWords),

        "la-all" | "latin-all" | "la" | "latin" => Some(Lang::LaAllWords),
        "la-com" | "la-common" | "latin-common" => Some(Lang::LaCommonWords),
        _ => None,
    }
}

pub fn lang_to_string(lang : Lang) -> &'static str
{
    match lang {
        Lang::EnAllWords => "all english words",
        Lang::EnCommonWords => "common english words",
        Lang::EnNytWords => "valid new york times wordle words",
        Lang::FrAllWords => "all french words",
        Lang::LaAllWords => "all latin words",
        Lang::LaCommonWords => "common latin words",
        _ => "a custom word list"
    }
}

pub fn get_filepath(name : &'static str) -> String {
    let directory = "./lists";
    format!("{directory}/{name}")
}

impl Lang { 
    pub fn get_filename(&self) -> &'static str {
        let name;
        match self {
            Lang::EnAllWords => name="en_all_words.txt",
            Lang::EnCommonWords => name="en_com_words.txt",
            Lang::EnNytWords => name="en_nyt_words.txt",
            Lang::FrAllWords => name="fr_all_words.txt",
            Lang::LaAllWords => name="la_all_words.txt",
            Lang::LaCommonWords => name="la_com_words.txt",
            _=> {
                eprintln!("Error: invalid enum passed to get_filename()");
                name="unknown";
            }
        };
        /* safe (rust) */
        name
    }

}

pub fn get_list_vec() -> Vec<Lang>{
    vec![
        Lang::EnAllWords,
        Lang::EnCommonWords,
        Lang::EnNytWords,
        Lang::FrAllWords,
        Lang::LaAllWords,
        Lang::LaCommonWords]
}

