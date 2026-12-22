# Rust course

A Rust course for people who already write code in a high-level language and have never had to think about memory. It is played with the [Extensible Learning System](https://github.com/circlePulse/Extensible-Learning-System), whose README explains how to set it up.

So far there are four modules, with 45 units: **Toolchain and Cargo**, **Rust syntax, fast**, **Stack and heap**, and **Ownership**.

## What is in here

- `course.json` is the course.
- `code/` holds the longer pieces of code that the course refers to: starting code, tests, and right and wrong answers.
- `checked.json` records which units passed the course check, and with which compiler. A unit that was changed since stays closed until it is checked again.
- [`ANSWERS.md`](ANSWERS.md) is the answer sheet for testing the app. **It gives away every answer.**

## Test the app without knowing Rust

Open the answer sheet beside the app and try its right and wrong answers. With little time, these units of the module **Ownership** cover the most:

- **2, Follow a String through memory:** step forward and back, and watch the cables.
- **6, Fix a use after a move:** paste one right answer and one wrong one.
- **11, Cause the error on purpose:** the compiler has to complain, but with the right error.
- **13, Run a cloakroom:** a project with three milestones.

## Change the course

After a change, run these in the player's folder:

```sh
npm run check -- ../ELS-Rust-courss
npm run answers -- ../ELS-Rust-courss
```

One known limit: in unit 8 of Ownership, a solution that shrinks the letter's spare memory before adding to it would be told that it made a copy.
