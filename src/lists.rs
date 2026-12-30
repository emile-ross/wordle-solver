use crate::read;
use crate::validate;


#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Lang {
    EnAllWords,
    EnCommonWords,
    EnNytWords,
    FrAllWords,
    LaAllWords,
    LaCommonWords,
    CustomWords
}

#[allow(dead_code)]
pub fn print_results(list : read::WordList, word_count : usize) {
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

pub fn convert_to_lang(src_language: &String) -> Option<Lang> {
    /* attempt to match the filename with the language */
    let language : &String = &src_language.to_lowercase();

    match language.as_str() {
        "en-all" | "en" | "all" => Some(Lang::EnAllWords),
        "en-com" | "en-common" | "common" => Some(Lang::EnCommonWords),
        "en-nyt" | "nyt" => Some(Lang::EnNytWords),
        "fr-all" | "fr" => Some(Lang::FrAllWords),

        "la-all" | "latin-all" | "la" | "latin" => Some(Lang::LaAllWords),
        "la-com" | "la-common" | "latin-common" => Some(Lang::LaCommonWords),
        "custom" | "c" | "custom-list" => Some(Lang::CustomWords),
        _ => None,
    }
}

impl Lang {
    pub fn get_filename(&self) -> Option<&'static str> {
        match self {
            Lang::EnAllWords => Some("en_all_words.txt"),
            Lang::EnCommonWords => Some("en_com_words.txt"),
            Lang::EnNytWords => Some("en_nyt_words.txt"),
            Lang::FrAllWords => Some("fr_all_words.txt"),
            Lang::LaAllWords => Some("la_all_words.txt"),
            Lang::LaCommonWords => Some("la_com_words.txt"),
            Lang::CustomWords => None
        }
    }

    pub fn lang_to_string(&self) -> &'static str {
        match self {
            Lang::EnAllWords => "all english words",
            Lang::EnCommonWords => "common english words",
            Lang::EnNytWords => "valid new york times wordle words",
            Lang::FrAllWords => "all french words",
            Lang::LaAllWords => "all latin words",
            Lang::LaCommonWords => "common latin words",
            Lang::CustomWords => "a custom word list"
        }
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
