# Fact check: module Ownership

No statement in the module is plainly false. There are five findings: one unstated condition, two misleading, two nitpicks. In order of weight:

## 1. `cleanup`: **unstated condition**

- Where: `blocks`, the prose after the `Noisy` program, last sentence.
- Words: "Giving a `mut` variable a new value also frees the old one, right away."
- What is wrong: it only holds if the variable still owns the old value. If the value was moved out first, nothing is freed. The common case is `text = change(text);`, where the old value goes into the function and comes back. A learner who believes the sentence expects a "freeing" line there. The module also never says that a moved variable can be used again once it has a new value, although `copy-or-move` (`explain`) names only two things that decide whether a line is a problem.
- Confirmed: `lab/e/assign.rs` with `Noisy`. `a = Noisy { .. }` prints "freeing old" at once. `a = same(a)` prints nothing. After `let b = a;`, `a = Noisy { .. }` prints nothing, compiles, and `a` can be read again. An allocator log shows the same for `String` (`lab/d/diag.rs`, "drop / assign").
- Replacement: "Giving a `mut` variable a new value also frees the old one, right away, if the variable still owns it. If it had given its value away, there is nothing to free, and you can use the variable again."

## 2. `break-it`: **misleading**

- Where: `mustReject`, "The right error plus another one", `why`.
- Words: "Changing a variable without `mut` adds E0596."
- What is wrong: true for the code shown, which calls `push`, but not in general. Giving a variable without `mut` a new value is E0384, and that is the error the learner met in module 2, unit `variables`. So the sentence contradicts what they saw.
- Confirmed: `lab/e/assign_nomut.rs` (`holder = String::from("B8");`) gives only E0384. `wrong-two-errors.rs` (`holder.push('!')`) gives E0596 and E0382.
- Replacement: "E0382 is there, but the task asks for no other error. Calling `push` on a variable without `mut` adds E0596."

## 3. `after-the-call`: **misleading** (a promise from module 3 that is not kept)

- Where: `explain`. Nothing here is wrong by itself; something is missing.
- Words: "Passing a `String` to a function is a move, just like `let b = a;`."
- What is wrong: COURSE.md, unit `a-list-that-grows`, says that after `for depth in depths` the list is used up, and "A later module, Ownership, explains why". This module never mentions a `for` loop. The learner is left with two kinds of move, `let` and a function call, and no explanation for the third one they already met.
- Confirmed: a search of `ownership.json` for loops finds nothing. `lab/e/vecfor.rs` (a `Vec` used after `for`) gives E0382, and the message says that the loop "moves `depths`".
- Replacement: add after the first paragraph: "A `for` loop does the same with a `Vec`. `for depth in depths` moves the list into the loop, so you cannot use `depths` afterwards."

## 4. `copy-and-clone`: **nitpick**

- Where: `blocks`, prose after the first program.
- Words: "They include whole numbers, floating-point numbers, `bool` and `char`."
- What is wrong: "include" keeps it true, but two types the learner has used since modules 1 and 2 are missing: a text between quotes, and an array of numbers. Someone who tries `let a = "hi"; let b = a;` will find that `a` still works, right after learning that text moves.
- Confirmed: `lab/e/copies.rs` prints both variables after the copy, for a text between quotes and for `[1, 2]`.
- Replacement: "They include whole numbers, floating-point numbers, `bool` and `char`, and also a fixed text between quotes, and an array of numbers."

## 5. `cloakroom`: **nitpick**

- Where: milestone `hand-back`, `mustReject`, "Using swap_remove", `why`.
- Words: "It is faster, but it changes the order."
- What is wrong: not for the last two coats. With four coats, `swap_remove(2)` and `swap_remove(3)` give the same list as `remove`. A learner who tries number 1 of three coats, as `main.rs` does, sees the right order.
- Confirmed: `lab/e/swap.rs`.
- Replacement: "It is faster, but it can change the order."

## Units without findings

- `one-owner`
- `watch-a-move`
- `copy-or-move` (its `explain` is fine once finding 1 is fixed)
- `use-after-move`
- `into-a-function`
- `give-it-back`
- `cleanup-order`
- `ownership-quiz`

## What was checked

- Programs: every program in the module was compiled and run. All results, error codes and descriptions of messages match.
- Exercises and project: every solution passes, and every `mustReject` fails with the test or error code named in `caughtBy`. The hints lead to a passing answer. `main.rs` stops where the text says.
- Diagrams: all five were checked step by step with an allocator that logs each request, growth and free (`lab/d/diag.rs`). Addresses, lengths, capacities, moved and freed states all match. Growing made the old block longer here (the text kept its address), which the notes allow for. The three `proof.rs` files pass.
- Not checked: the six `trials` files named in the JSON are not in the `code` folder. The tests use a `track` module that "comes with the app" and is not there either, so I used a stand-in that follows a block of memory while it grows. The colour of the cable could not be seen.
- Left alone on purpose: "The rule always holds" (`one-owner`) and "Every owner frees its value" (`ownership-quiz`) have an exception in `mem::forget`. No beginner is misled by that.
