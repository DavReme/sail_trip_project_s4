fn main() {
    let number: u8 = 12;
    let title: &str = "Rust Programmer";
    let text: &str = "Wellcome to the family, son!";

    apply_to_jobs(number, title);

    println!("{}\n{}", is_even(number), is_even(9));

    println!("{0} & {1} for verification...",
    alphabets(text).0, alphabets(text).1);  //I know i'm making the
                                            //program compile the
                                            //function twice and i
                                            //could do better
}

fn apply_to_jobs(number: u8, title: &str) {
    println!("I'm applying to {number} {title} jobs.");
}

fn is_even(number: u8) -> bool {
    if number % 2 == 0 {
        true
    } else {
        false
    }
}

fn alphabets(text: &str) -> (bool, bool) {
    let mut tuple: (bool, bool) = (false, false);

    if text.contains('a') {
        tuple.0 = true;
    } else if text.contains('z') {
        tuple.1 = true;
    }
    tuple
}
