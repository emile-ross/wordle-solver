use crate::read;

pub fn safe_validate(word_lookup : String, list : read::WordList)
{
    /* TODO: 
     * read line by line 
     * don't get the line count 
     * check if the first character matches
     * return if it doesn't 
     * continue parsing
     */
}

pub fn word_to_vec(word: String) -> [u8; 5]
{
    word.as_bytes()
        .try_into()
        .expect("The word doesn't contain 5 letters")
}

pub fn vec_to_word(word : [u8; 5]) -> String
{
    return std::str::from_utf8(&word)
        .unwrap()
        .to_owned();
}
