fn safe_validate(word_lookup : String)
{
    /* TODO: 
     * read line by line 
     * don't get the line count 
     * check if the first character matches
     * return if it doesn't 
     * continue parsing
     */
}

pub fn vec_to_word(word : [u8; 5]) -> String
{
    return std::str::from_utf8(&word).unwrap().to_owned();
}
