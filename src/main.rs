use std::env;
use std::io::Write;

use crate::argon::ArgonService;

mod argon;

fn main() {
	dotenv::dotenv().ok();

	let args: Vec<String> = env::args().collect();

	let items_count = args.iter().count();

	if items_count < 2 {
		println!("you should provide a password!");
		return;
	}

	let to_argonize = args[1].to_string();

	let start = std::time::Instant::now();

	let result = ArgonService::encrypt(to_argonize);

	let end = std::time::Instant::now();

	let time_taken = end - start;

	println!("result: {}", result);
	println!("it took {}ms", time_taken.as_millis());

	let mut output_file = std::fs::File::create("./result.txt").expect("could not open file for output");
	output_file.lock().expect("could not lock file!");
	output_file.write_all(result.as_bytes()).expect("could not write to file!");
	output_file.unlock().expect("could not unlock file!");
	drop(output_file);


	println!("also added to result.txt to avoid any cp errors")
}
