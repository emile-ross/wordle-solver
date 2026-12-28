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

pub fn vec_to_word(word : [u8; 5]) -> String {
    std::str::from_utf8(&word)
        .unwrap()
        .to_owned()
}

pub fn all_word_validate(word_lookup : [u8; 5]) -> Vec<bool> {
    /* for loop on all lists 
     * and call safe_validate each time */
    let all_lists = lists::get_list_vec();

    let mut found : Vec<bool> = Vec::new();

    for slist in &all_lists {
        let return_val = slist.get_filename();
        if return_val.is_none() {
            exit(1);
        }
        let (list, _count) = read::read_words(&read::get_filepath(return_val.expect("Filename undefined")));
        found.push(safe_validate(word_lookup, list));
    }

    display_found(found.as_ref(), all_lists);
    found
}

fn display_found(found : &Vec<bool>, language : Vec<lists::Lang>) {
    for i in 0..language.len() {
        let list_name = language[i].lang_to_string();
        if found[i] {
            println!("Found in : {list_name}");
        } else {
            println!("Not found in : {list_name}");
        }
    }
}

