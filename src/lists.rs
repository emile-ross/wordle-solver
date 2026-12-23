use crate::read;
use crate::validate;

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

