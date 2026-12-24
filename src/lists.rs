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
    UndefinedList
}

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

pub fn convert_to_lang(src_language: &String) -> read::ListLang
{
    /* attempt to match the filename with the language */
    println!("{src_language}");

    let mut ret : read::ListLang = read::ListLang::UndefinedList;
    let language : String = src_language.to_lowercase().to_string();

    match language.as_str() {
        "en-all" | "en" | "all" => ret=ListLang::EnAllWords,
        "en-com" | "en-common" | "common" => ret=ListLang::EnCommonWords,
        "en-nyt" | "nyt" => ret=read::ListLang::EnNytWords,
        "fr-all" | "fr" => ret=read::ListLang::FrAllWords,
        "la-all" | "latin-all" | "la" | "latin" => ret=read::ListLang::LaAllWords,
        "la-com" | "la-common" | "latin-common" => ret=read::ListLang::LaCommonWords,
        &_=> {
            eprintln!("Error: convert_to_lang() unknown language specifier");
        }
    }
    return ret;
}

