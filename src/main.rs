use std::ffi::CString;
use std::os::raw::{c_char, c_int};
use std::process::exit;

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
    /* iterates over the argument array with the i iterator */
    for (i, arg) in argv.iter().enumerate() {
        if arg == "--version" {
            println!("version {}", env!("CARGO_PKG_VERSION"));
            exit(0);
        } else if arg == "-v" || arg == "--validate" {
            let word = argv.get(i + 1).expect("Error");
            let c_word = CString::new(word.as_str()).unwrap();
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



unsafe extern "C" {
    fn c_main(argc: c_int, argv: *const *const c_char) -> c_int;
    fn validate_word(command_word_string: *const c_char);
}
