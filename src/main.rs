use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::process::exit;
use std::sync::atomic::{AtomicBool, Ordering};

mod read;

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
                duplicate_modes();
            }
            let word = argv.get(i + 1).expect("Error: missing argument following -v flag");
            let up_word = word.to_uppercase();  /* make the word uppercase */
            let c_word = CString::new(up_word.as_str()).expect("failed to convert argument to CString type");
            unsafe {
                validate_word(c_word.as_ptr());
            }
            exit(0);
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
                duplicate_modes();
                eprintln!("Error: Invalid mode");
                eprintln!("Choose between parsing mode (search with criterias) or validate mode (check if a word exists)");
            }
        }
    }
    if mode.is_none() {
        eprintln!("Unknown parsing mode");
        list_modes();
        exit(1);
    }
}

fn _get_letter(data_ch: &mut char, argument: String)
{
    let char_vec: Vec<char> = argument.chars().collect();
    *data_ch = char_vec[0];
    for letter in argument.chars() {
        println!("{}", letter);
    }
}

fn check_pkg(package_name: String) -> bool
{
    let is_installed: bool = which::which(package_name).is_ok();
    if VERBOSE.load(Ordering::Relaxed) {
        println!("Package is installed: {}", is_installed);
    }
    return is_installed;
}

fn duplicate_modes() {
    eprintln!("Error: invalid mode order");
    eprintln!("Two modes cannot be combined");
    list_modes();
}

fn list_modes() {
    eprintln!("Choose between parsing mode (search with criterias) or validate mode (check if a word exists)");
}


unsafe extern "C" {
    fn c_main(package_installed: bool, argc: c_int, argv: *const *const c_char) -> c_int;
    fn validate_word(command_word_string: *const c_char);
}
