use std::env;
use std::io::{self, Write};
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        return;
    }
    let start = Instant::now();
    let tickets = lotto::convert_tickets_to_bitmap(&args[1]);
    println!("convert_tickets_to_bitmap took: {:?}", start.elapsed());
    
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        print!("Enter winning numbers (space separated): ");
        stdout.flush().unwrap();
        let mut input = String::new();
        if stdin.read_line(&mut input).is_err() {
            break;
        }
        let input = input.trim();
        if input.eq_ignore_ascii_case("exit") {
            println!("Exiting...");
            break;
        }
        let nums: Vec<u32> = input.split_whitespace().filter_map(|s| s.parse().ok()).collect();
        if nums.len() != 5 {
            continue;
        }
        let winning = lotto::nums_to_bitmap(&nums);
        let start = Instant::now();
        let counts = lotto::count_match_frequencies(&tickets, winning);
        println!("count_match_frequencies took: {:?}", start.elapsed());
        println!("{} {} {} {}", counts[0], counts[1], counts[2], counts[3]);
    }
}