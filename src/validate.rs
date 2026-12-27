use crate::read;
use crate::lists;

pub fn safe_validate(word_lookup : [u8; 5], list : read::WordList) -> bool {
    /* TODO: 
     * binary search
     * return if it doesn't 
     * continue parsing */

    /* this is very slow O(1) 
     * binary search would square root that */
    for word in list {
        if word == word_lookup {
            println!("Matched");
            return true;
        }
    }
    false
}

pub fn word_to_vec(word: &String) -> [u8; 5]
{
    word.as_bytes()
        .try_into()
        .expect("The word doesn't contain 5 letters")
}

pub fn vec_to_word(word : [u8; 5]) -> String {
    std::str::from_utf8(&word)
        .unwrap()
        .to_owned()
}

pub fn all_word_validate(word_lookup : [u8; 5]) {
    /* for loop on all lists 
     * and call safe_validate each time */
    let all_lists = lists::get_list_vec();

    for slist in all_lists {
        println!("{}", read::get_filepath(slist.get_filename()));
        let (list, count) = read::read_words(&read::get_filepath(slist.get_filename()));
        let found = safe_validate(word_lookup, list);
        if found {
            println!("found");
        } else {
            println!("not found");
        }
        println!("{}", lists::lang_to_string(slist));
    }
}

