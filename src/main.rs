use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use std::io::Write;
fn flush() {
    std::io::stdout().flush().expect("clogged");
}
fn main() {
    let mut args = std::env::args();
    args.next();
    match args.next() {
        Some(cmd) => match cmd.as_str() {
            "--encode" | "-e" => {
                let remaining_text = args.collect::<Vec<_>>().join(" ");
                let encoded = BASE64_STANDARD.encode(remaining_text.as_bytes());
                println!("encoded below");
                flush();
                println!("{}", encoded);
            }
            "--decode" | "-d" => {
                let remaining_text: String = args.collect();
                let decoded = String::from_utf8(
                    BASE64_STANDARD
                        .decode(remaining_text.as_bytes())
                        .expect("failed to decode"),
                )
                .expect("failed to parse utf8");
                println!("decoded below");
                flush();
                println!("{}", decoded);
            }
            other_cmd => eprintln!("{:?} is not a recognized command", other_cmd),
        },
        None => eprintln!("Must indicate \"--encode <text>\" or \"--decode <text>\""),
    }
}
