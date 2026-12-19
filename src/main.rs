use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::process::exit;
use std::env;
use std::fs;


fn main()
{
    arguments_parsing(std::env::args().collect());

    let arguments: Vec<CString> = std::env::args()
        .map(|arg| CString::new(arg).unwrap())
        .collect();

    let mut argv: Vec<*const c_char> = arguments
        .iter()
        .map(|arg| arg.as_ptr())
        .collect();

    argv.push(std::ptr::null());

    let argc = (arguments.len()) as c_int;
    unsafe {
        c_main(argc, argv.as_ptr());
    }
}

fn arguments_parsing(argv: Vec<String>)
{
    check_pkg(argv.get(0).expect("Expected a first argument in the command (command name)").clone());
    /* iterates over the argument array with the i iterator */
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--version" {
            println!("version {}", env!("CARGO_PKG_VERSION"));
            exit(0);
        } else if arg == "-v" || arg == "--validate" {
            let word = argv.get(i + 1).expect("Error: missing argument following -v flag");
            let up_word = word.to_uppercase();  /* make the word uppercase */
            let c_word = CString::new(up_word.as_str()).expect("failed to convert argument to CString type");
            unsafe {
                validate_word(c_word.as_ptr());
            }
            exit(0);
        }
    }
}

fn get_letter(data_ch: &mut char, argument: String)
{
    let char_vec: Vec<char> = argument.chars().collect();
    *data_ch = char_vec[0];
}

fn check_pkg(package_name: String)
{
    let is_installed: bool = which::which(package_name).is_ok();

    println!("installed: {}", is_installed);
}

unsafe extern "C" {
    fn c_main(argc: c_int, argv: *const *const c_char) -> c_int;
    fn validate_word(command_word_string: *const c_char);
}

fn file_reading()
{
    let file_path = "./word_list_files";
    let input: String = fs::read_to_string(file_path).unwrap();
    println!("{}", input);

    let files : Vec<String> = [
        "en_all_words.txt".to_string(),
        "en_com_words.txt".to_string(),
        "en_nyt_words.txt".to_string(),
        "fr_all_words.txt".to_string(),
        "la_all_words.txt".to_string(),
        "la_com_words.txt".to_string()
    ].to_vec();
}
