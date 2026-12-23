use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::process::exit;
use std::sync::atomic::{AtomicBool, Ordering};

mod read;
mod errors;
mod validate;

#[derive(PartialEq)]
enum ParsingMode {
    Validate,
    Solver
}

/* TODO use " 'impl Config' with a struct" see https://doc.rust-lang.org/std/keyword.impl.html */
static VERBOSE: AtomicBool = AtomicBool::new(false);

fn main()
{
    let safe_args : Vec<String> = std::env::args().collect();
    arguments_parsing(safe_args.clone());

    let arguments: Vec<CString> = std::env::args()
        .map(|arg| CString::new(arg).unwrap())
        .collect();

    let mut argv: Vec<*const c_char> = arguments
        .iter()
        .map(|arg| arg.as_ptr())
        .collect();

    argv.push(std::ptr::null());

    let package_installed : bool = check_pkg(safe_args.get(0).
        expect("Expected a first argument in the command (command name)").clone());
    let argc : c_int = (arguments.len()) as c_int;
    unsafe {
        c_main(package_installed, argc, argv.as_ptr());
    }
}

fn arguments_parsing(argv: Vec<String>)
{
    let mut word_search: Option<String> = None;
    let mut mode : Option<ParsingMode> = None;
    /* iterates over the argument array with the i iterator */
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--version" {
            println!("version {}", env!("CARGO_PKG_VERSION"));
            exit(0);
        } else if arg == "-v" || arg == "--validate" {
            if mode.is_none() {
                mode = Some(ParsingMode::Validate);
            } else {
                errors::duplicate_modes();
                exit(1);
            }
            word_search = Some(argv.get(i + 1)
                .expect("Error: missing argument following -v flag")
                .to_uppercase()
                .to_owned());
        }
        else if arg == "-w" || arg == "--word-list"
        {
            let ret : read::ListLang = read::convert_to_lang(argv.get(i + 1).expect("Error: missing next argument (expected word list specifier)"));
            read::get_filename(ret);
        }
        else if arg == "--verbose" || arg == "--debug"
        {
            VERBOSE.store(true, Ordering::Relaxed);
        }
        else if arg == "-s" || arg == "-x" || 
            arg == "-a" || arg == "-i" {
            if mode.is_none() {
                mode = Some(ParsingMode::Solver);
            } else if mode != Some(ParsingMode::Solver) {
                errors::duplicate_modes();
            }
        }
    }

    if mode.is_none() {
        eprintln!("Unknown parsing mode");
        errors::list_modes();
        exit(1);
    }

    if mode == Some(ParsingMode::Validate)
    {
        println!("Entering validating part");

        // let word_count : u64 = 1000;
        let (list, count)  = read::read_words("words.txt");
        print_results(list, count);
        
        let c_word = CString::new(word_search.expect("Uninitialised word_search String (logical error)").as_str()).expect("failed to convert argument to CString type");
        unsafe {
            validate_word(c_word.as_ptr());
        }
        exit(0);
    }
}

fn _get_letter(data_ch: &mut char, argument: String)
{
    let char_vec: Vec<char> = argument.chars().collect();
    *data_ch = char_vec[0];
    for letter in argument.chars() {
        println!("{letter}");
    }
}

fn check_pkg(package_name: String) -> bool
{
    let is_installed: bool = which::which(package_name).is_ok();
    if VERBOSE.load(Ordering::Relaxed) {
        println!("Package is installed: {is_installed}");
    }
    return is_installed;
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

unsafe extern "C" {
    fn c_main(package_installed: bool, argc: c_int, argv: *const *const c_char) -> c_int;
    fn validate_word(command_word_string: *const c_char);
}

