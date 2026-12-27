# Rust course

A Rust course for people who already write code in a high-level language and have never had to think about memory. It is played with the [Extensible Learning System](https://github.com/circlePulse/Extensible-Learning-System), whose README explains how to set it up.

So far there are twelve modules, with 229 units: **Toolchain and Cargo**, **Rust syntax, fast**, **Stack and heap**, **Ownership**, **Borrowing**, **Slices and strings**, the **Borrow checker clinic**, **Structs and enums**, **Collections**, **Errors**, **Crates and tests**, and **Traits and generics**.

## What is in here

- `course.json` is the course.
- `code/` holds the longer pieces of code that the course refers to: starting code, tests, and right and wrong answers. **It gives away answers too.**
- `hidden/`, when there is one, holds modules that are written but not shown in the app. To show one, add the contents of its file to the end of `modules` in `course.json`, then run the two commands at the end of this page.
- `checked.json` records which units passed the course check, and with which compiler. A unit that was changed since stays closed until it is checked again.
- [`ANSWERS.md`](ANSWERS.md) is the answer sheet for testing the app. **It gives away every answer.**

## Test the app without knowing Rust

Open the answer sheet beside the app and try its right and wrong answers. With little time, these units cover the most:

- **Toolchain and Cargo, 7, Cause an error on purpose:** the compiler has to complain, but with the right error.
- **Rust syntax, fast, 10, First functions:** paste one right answer and one wrong one.
- **Stack and heap, 2, The stack:** step forward and back, and watch the frames.
- **Ownership, 15, Run a cloakroom:** the project of the module, in three steps.
- **Borrowing, 13, Where a borrow ends:** step through the picture that shows beside the code how long each borrow lasts.

## Change the course

After a change, run these in the player's folder:

```sh
npm run check -- ../ELS-Rust-courss
npm run answers -- ../ELS-Rust-courss
```

Most memory diagrams in lessons have a hidden program in `code/`, called `program.rs` or similar, that goes through the same steps. The check runs it and compares it with the picture, so change both together.

Every coding task has a file `trials.rs` with more right and wrong answers, which the check tries as well. Most of them were written independently, from the text of the task alone, without seeing the tests. If the app ever judges an answer wrongly, add that answer there first, and then fix the tests or the text of the task.

What the checks cannot see:

- In tasks that are judged by what the program prints, such as **Repair the ticket prices** or **Write a program with arrays and tuples**, the app cannot tell a calculated result from one that was typed in.
- In **Ownership**, a text or a coat that is emptied and then filled again with the same words still counts as the same one.
