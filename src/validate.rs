use colorize::AnsiColor;
use crate::exit;
use crate::read;
use crate::lists;

pub fn safe_validate(word_lookup : [u8; 5], list : read::WordList) -> bool {
     /* TODO binary search
     * return if it doesn't 
     * continue parsing */

    /* this is very slow O(1) 
     * binary search would square root that */
    for word in list {
        if word == word_lookup {
            return true;
        }
    }
    false
}

pub fn word_to_vec(word: &String) -> [u8; 5] {
    word.as_bytes()
        .try_into()
        .expect("The word doesn't contain 5 letters")
}

#[allow(dead_code)]
pub fn vec_to_word(word : [u8; 5]) -> String {
    std::str::from_utf8(&word)
        .unwrap()
        .to_owned()
}

pub fn all_word_validate(package_installed : bool, all_lists : &Vec<lists::Lang>, word_lookup : [u8; 5]) -> Vec<bool> {
    /* for loop on all lists 
     * and call safe_validate each time */

    let mut found : Vec<bool> = Vec::new();

    for slist in all_lists {
        let return_val = slist.get_filename();
        if return_val.is_none() {
            exit(1);
        }
        let (list, _count) = read::read_words(&read::get_filepath(package_installed, return_val.expect("Filename undefined")));
        found.push(safe_validate(word_lookup, list));
    }

    found
}

pub fn display_found(found : &Vec<bool>, language : Vec<lists::Lang>) {
    let mut was_found_once : bool = false;
    for i in 0..language.len() {
        let list_name = language[i].lang_to_string();
        if found[i] {
            println!("Found in : {}",
                list_name.bold());
            was_found_once = true;
        } else {
            println!("Not found in : {list_name}");
        }
    }
    if !was_found_once {
        println!("{}", 
            "Not found in any word list".red().bold());
    }
}

