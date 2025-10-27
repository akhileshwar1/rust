use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
   let first = String::from("Akhil");
   let full = first;
   println!("{first}");
}

fn do_nothing(mut name: String) -> String {
    name.push_str("jr");
    name
}

/* ah so rust avoids undefined behaviour by the following rules:
 * No manual memory mangement using free/malloc, done automatically when the owner goes out of the
 * stack frame.
 * BUt even after the first step, the above code doesn't help because it
 * is accessing the deallocated heap pointer in first(push_str uses a larger allocation to put jr
 * in there)
 * so we come up with another rule that is anywhere where the ownership is moved, you can't use the
 * previous owner again.
