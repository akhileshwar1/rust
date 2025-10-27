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
 * we run into another problem though, the if we want to print the heap's value we instead use full
 * but that code is quite verbose, enter references, where they are pointers too but they point to 
 * the box containing the pointers of other pointers.
 * box is an owned pointer. refernce is a non owning pointer.
 * Pointer Safety Principle: data should never be aliased and mutated at the same time.
 *Data can be aliased. Data can be mutated. But data cannot be both aliased and mutated.
  For example, Rust enforces this principle for boxes (owned pointers) by disallowing aliasing.
  Assigning a box from one variable to another will move ownership, invalidating the previous variable.
  Owned data can only be accessed through the owner — no aliases.
 * SO for non owning pointers aka references we have the borrow checker.
 * The borrow checker basically enforces the principle by throwing errors.
 * */
