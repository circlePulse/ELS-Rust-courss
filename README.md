# Rust course

A Rust course for people who already write code in a high-level language and have never had to think about memory. It is played with the [Extensible Learning System](https://github.com/circlePulse/Extensible-Learning-System), whose README explains how to set it up.

So far there are three modules, with 32 units: **Toolchain and Cargo**, **Rust syntax, fast**, and **Stack and heap**. A fourth, **Ownership**, is written but hidden for now.

## What is in here

- `course.json` is the course.
- `code/` holds the longer pieces of code that the course refers to: starting code, tests, and right and wrong answers.
- `hidden/` holds modules that are written but not shown in the app. To show one, add the contents of its file to the end of `modules` in `course.json`, then run the two commands at the end of this page.
- `checked.json` records which units passed the course check, and with which compiler. A unit that was changed since stays closed until it is checked again.
- [`ANSWERS.md`](ANSWERS.md) is the answer sheet for testing the app. **It gives away every answer.**

## Test the app without knowing Rust

Open the answer sheet beside the app and try its right and wrong answers. With little time, these units cover the most:

- **Toolchain and Cargo, 7, Break it on purpose:** the compiler has to complain, but with the right error.
- **Rust syntax, fast, 9, First functions:** paste one right answer and one wrong one.
- **Stack and heap, 2, Calls stack up:** step forward and back, and watch the frames.

## Change the course

After a change, run these in the player's folder:

```sh
npm run check -- ../ELS-Rust-courss
npm run answers -- ../ELS-Rust-courss
```

One known limit, in the hidden module: in unit 8 of Ownership, a solution that shrinks the letter's spare memory before adding to it would be told that it made a copy.
