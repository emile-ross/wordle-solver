use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::process::exit;
use std::sync::atomic::{AtomicBool, Ordering};

mod read;
mod lists;
mod errors;
mod validate;

#[derive(PartialEq)]
enum ParsingMode {
    Validate,
    Solver
}

/* TODO use " 'impl Config' with a struct" see https://doc.rust-lang.org/std/keyword.impl.html */
static VERBOSE: AtomicBool = AtomicBool::new(false);

fn main() {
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

    /* execute C code after everything in rust is done
     * (some sort of fallback I guess */
    unsafe {
        c_main(package_installed, argc, argv.as_ptr());
    }
}

fn arguments_parsing(argv: Vec<String>) {

    let mut word_search: Option<String> = None;
    let mut mode : Option<ParsingMode> = None;
    let mut file_type_specified : Option<lists::Lang> = None;

    /* iterates over the argument array with the i iterator */
    for (i, arg) in argv.iter().enumerate() {
        if arg == "-v" || arg == "--validate" {
            if mode.is_none() {
                mode = Some(ParsingMode::Validate);
            } else {
                errors::duplicate_modes();
                exit(1);
            }
            word_search = Some(argv.get(i + 1)
                .expect("Error: missing argument following -v flag")
                .to_uppercase() /* TODO keep reference of the old word and display it with the original capitalisation in the end print */
                .to_owned());

        } else if arg == "-w" || arg == "--word-list" {
            let list_specifier = argv.get(i + 1)
                .expect("Error: missing next argument (expected word list specifier)");
            let ret : lists::Lang = lists::convert_to_lang(list_specifier)
                .expect("Unknown word list specifier");
            
            file_type_specified = Some(ret);

        } else if arg == "--verbose" || arg == "--debug" {
            VERBOSE.store(true, Ordering::Relaxed);

        } else if arg == "-s" || arg == "-x" || 
            arg == "-a" || arg == "-i" {

            if mode.is_none() {
                mode = Some(ParsingMode::Solver);

            } else if mode != Some(ParsingMode::Solver) {
                errors::duplicate_modes();
            }
        } else if arg == "--version" {
            println!("wordle-solver version: {}", env!("CARGO_PKG_VERSION"));
            println!("By Emile Ross");
            println!("source code: https://github.com/emile-ross/wordle-solver");
            exit(0);
        }
    }

    if mode.is_none() {
        eprintln!("Unknown parsing mode");
        errors::list_modes();
        exit(1);
    }

    if mode == Some(ParsingMode::Validate)
    {
        let (list, _count);
        let mut lists_parsed : Vec<lists::Lang> = Vec::new();

        if file_type_specified.is_some() {

            let filename = file_type_specified.unwrap().get_filename();
            if filename.is_some() {
                println!("Some Value");
            } else {
                exit(1);
            }
            let file_path : String = read::get_filepath(filename.expect("No filename"));
            (list, _count) = read::read_words(&file_path);
            lists_parsed.push(lists::Lang::CustomWords);/* since this is defined if we specify an irregular path */
            /* count is needed for binary search */
            let word_found : bool = validate::safe_validate(validate::word_to_vec(word_search.as_ref().expect("Undefined word to search")), list);

            let list_name = lists::Lang::EnAllWords.lang_to_string();
            if word_found {
                println!("Found in {list_name}")
            } else {
                println!("Word was not found in {list_name}");
            }
        } else {
            validate::all_word_validate(validate::word_to_vec(word_search.as_ref().expect("Undefined word to search")));
        }

        let c_word = CString::new(word_search.as_ref()
            .expect("Uninitialised word_search String (logical error)").as_str()).expect("failed to convert argument to CString type");
        unsafe {
            validate_word(c_word.as_ptr());
        }
        exit(0);
    }
}

fn _get_letter(data_ch: &mut char, argument: String) {
    let char_vec: Vec<char> = argument.chars().collect();
    *data_ch = char_vec[0];
    for letter in argument.chars() {
        println!("{letter}");
    }
}

fn check_pkg(package_name: String) -> bool {
    let is_installed: bool = which::which(package_name).is_ok();
    if VERBOSE.load(Ordering::Relaxed) {
        println!("Package is installed: {is_installed}");
    }
    return is_installed;
}

unsafe extern "C" {
    fn c_main(package_installed: bool, argc: c_int, argv: *const *const c_char) -> c_int;
    fn validate_word(command_word_string: *const c_char);
}
