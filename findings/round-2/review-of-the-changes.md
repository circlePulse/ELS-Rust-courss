# Review of the changes in Borrowing

Checked with rustc 1.100.1, edition 2024. Test programs are in `/tmp/blind6/q/a` and `/tmp/blind6/q/e`; file names are given in brackets.
All 13 lesson programs of the module that show a result give exactly the output or the error code that the text states.

`new-or-lent`, answered from the text alone: **Only `greeting`**. The compiler agrees, and so does the key. No option can be defended against it: `leader` compiles with `&String` (n1), and `greeting` gives E0515 with `&text` (n2) and E0308 with `text` (n3). "Because a `&String` is not possible" shuts out "Both".

## Worth fixing

### 1. `lend-to-change` (misleading)
> A shared reference is copied into the loop, but a mutable one moves, because there may be only one at a time.

> The other passes on a mutable reference that you already have: if `level` is a `&mut i32`, you write just `raise(level, 2)`.

Each sentence is true, but together they teach something false. After "a mutable one moves", a learner expects `level` to be used up by `raise(level, 2)`. It is not: `raise(level, 2); raise(level, 1); println!("{level}");` compiles and prints 6 (q6). Only the loop, and `let other = level;`, use it up (d1, d5).

Replacement for the end of the last sentence: "…you write just `raise(level, 2)`. The call only borrows it, so you can use `level` again afterwards. That is different from the loop above."

### 2. Error note E0614 (misleading)
> You have the value itself already, so take the star away.

This is wrong for the two most likely slips in this module, where a `&mut` was forgotten.
- `fn raise(mut level: i32) { *level += 1; }`: without the star it compiles, and the caller's number stays at 3 (m5, o4).
- `for depth in depths { *depth *= 2; }` in `main`, where `depths` is the list itself: without the star comes E0384, whose `help` says `mut depth`. That silences the error, and nothing in any list changes (o1, o2; o3 shows it with a clone).

Replacement: "There is a star in front of something that is not a reference. If you only want to read the value, take the star away. If you want to change a value that belongs to somebody else, a `&mut` is missing further up: in the type of the parameter (`level: &mut i32`), or in the loop (`for depth in &mut depths`)."

### 3. Error note E0502 (misleading)
> If the loan belongs to a `for` loop, it lasts until the loop is over. Then go through a clone, or collect the changes and make them after the loop.

For a loop that changes the values, the clone loses the changes without any error. `for i in &mut v { if *i > v[0] { *i = 0; } }` gives E0502 (h7). With `&mut v.clone()` it compiles, and `v` is still `[1, 2, 3]` (h7b). Copying `v[0]` before the loop, or going through the positions, gives `[1, 0, 0]` (o8). For `for x in &list` with a `push` inside, the advice works (h3).

Two smaller points: when the clash is inside a call, such as `add(&mut v, v.len())`, the message says "later used by call" and not "later used here" (h1). And "copy what you need" leads to E0507 for a text, `let first = names[0];` (h5).

Replacement from "Move that last use up": "Move that last use up, or copy what you need before the change (for a text, with `.clone()`). A `for` loop needs its loan until the loop is over. If the loop only reads, go through a clone, or collect the changes and make them after the loop. If it changes the values (`&mut`), a clone would lose the changes. Copy what you need before the loop, or go through the positions."

### 4. Error note E0499 (misleading)
> Finish with the first before you create the second.

This cannot be done for two places in one list, which is what a learner tries right after writing `swap`: `swap(&mut v[0], &mut v[1])` gives E0499 (g1, g6). The message then says "first borrow later used by call", so the quoted words are not there either. The compiler suggests `split_at_mut`, which is not taught.

Add: "Two places in the same list count as the same value. To exchange them, write `list.swap(0, 1)`. Otherwise copy one of the values out first." Quote only "first borrow later used". (`v.swap(0, 1)` checked in g7.)

### 5. Error note E0368 (misleading)
> If that is a reference to a number, such as `&mut i32`, […] put a star in front […]. If it is a text in quotes (`&str`), make it a `String` first

The usual case in this module is missing: `fn cheer(text: &mut String) { text += "!"; }` (b10). It is a text, so the learner takes the second piece of advice. `String::from(text)` gives E0277 (o5), and any new `String` leaves the caller's text as it was (o6). The star is right: `*text += "!"` (b10b). Someone who comes from Python also gets this error from `list += …` (b5, o11), and the note says nothing about lists.

Replacement: "`+=` (or `-=`, `*=`) does not work on the type on the left. If that is a mutable reference, such as `&mut i32` or `&mut String`, the value is at the other end. Put a star in front: `*level += 1`. If it is a text in quotes (`&str`), make it a `String` first: `String::from("…")`. To add to a list, use `push`."

### 6. `change-in-place` (ambiguous)
> After the loop, `depths` is used up, so do everything else with it before that.

"Before that" can mean "before the loop ends", so using `depths` inside the loop seems fine. It is not: `depths.len()` in the loop body gives E0382 (d2).

Replacement: "From the start of the loop, `depths` is used up, so do everything else with it before the loop."

### 7. Error note E0515 (misleading)
> Return the value itself: take away the `&` (or `.as_str()`) in the last line

- One item of a local list: `&c[0]` becomes `c[0]`, and that gives E0507 for a `Vec<String>` (i4, i4b). `c[0].clone()` works (i4c).
- `u.trim()` on a local `String`: there is no `&` and no `.as_str()` to take away (i1).

Add: "If it is only a part of a value, such as `&list[0]` or `text.trim()`, make a value of its own from it: `list[0].clone()`, `text.trim().to_string()`."

### 8. Error note E0597 (misleading)
> Create the value further out, so that it lives longer

This is the first advice, and it fails in a loop, the usual way to get this error besides an inner block. `all.push(&s)` with `s` made in each round (j2): with `s` further out, the next error is E0506 (j2b). Keeping the value itself works (j2c), but it comes last in the note.

Replacement: "A value goes out of scope while a reference to it is still needed. If the value is made in a loop, keep the value itself and not a reference to it. Otherwise create it further out, so that it lives longer, or use the reference before the value ends."

### 9. Error note E0369 (unclear)
> These two values cannot be combined or compared like this.

The note mentions comparing, but gives no advice for it. `==` on a `struct` or `enum` of your own (c4, c11) is probably the most usual way to get this error in later modules. Neither star nor `format!` helps, and `#[derive(PartialEq)]` does (o7). Two lists with `+` (c7) are not covered either.

Add: "If you compare values of a type that you made yourself, write `#[derive(PartialEq)]` above the type."

### 10. `readers-or-one-writer`, last callout (misleading, unclear)
> `for depth in &depths` borrows the list until the loop is over, so a program that changes the list inside it does not compile.

Not true if the loop ends right after the change: `if *depth > 5 { depths.push(1); break; }` compiles and runs (w1). Find, change and stop is a common pattern.

> There you still have to be careful yourself.

It does not say of what. The number of rounds is fixed at the start. After a `remove`, the last position is missing and the program panics (w3). After a `push`, the new value is never visited.

Replacement: "…so a program that changes the list and then goes on with the loop does not compile. A loop over positions, `for i in 0..depths.len()`, does not borrow the list between two uses. There you still have to be careful yourself: the number of rounds is fixed at the start, so if you remove a value, the last position is missing, and the program panics."

## Small things

### 11. `no-reference-outlives` (nitpick)
> A reference that came in can go out again:

The example below does something else. A `&Vec<String>` comes in, and a new `&String` to one of the names goes out.
Replacement: "If a value came in as a reference, a reference to it, or to a part of it, can go out again:"

### 12. `readers-or-one-writer` (nitpick)
> The compiler does not keep track of single places.

True for lists and arrays (v3, v5). For a tuple, which module 2 teaches, it does: `&mut boat.0` and `&mut boat.1` at the same time compile (v4).
Replacement: "The compiler does not keep track of single places in a list."

### 13. `lend-to-change`, list about the star (nitpick)
> To calculate with a number behind a `&mut`: `*level * 2`. With a plain `&`, it also works without the star.

True for sums. But `as`, which learners know from module 2 and need for an average, wants the star with both kinds: `depth as f64` gives E0606 (s5, o10). The compiler's `help` is good.
Add: "A conversion always needs it: `*level as f64`."

### 14. `readers-or-one-writer`, first line (nitpick)
> References come with two rules. This is the first

No rule has been stated at that point, and the second rule is never called that. Replacement: "References come with two rules. This unit is about the first." In `no-reference-outlives`, start the callout with "The second rule:".

### 15. `who-may-be-there` (nitpick)
> Which of these may there be at the same moment, if all of them are still needed?

Hard to read. Replacement: "Which of these can exist at the same moment, if all of them are still needed?"

### 16. `earlier-capacity` (nitpick)
The question asks what happens to the block, and the right answer talks about the number. Replacement for the question: "What happens when you `push` one more number?" Then change option c to "The block gets exactly one place longer".

### 17. Error note E0106 (nitpick)
> it has to say which one. The `help` in the message shows how, with `<'a>`.

The `help` does not choose one. It marks all of them. For `pick(names: &Vec<String>, n: &usize) -> &String`, the result is then tied to `n` as well, and a caller gets E0597 for `n` (k6, a9).
Add: "The `help` marks all of them. Leave `'a` only where the result can come from."

## Changed units without findings

- `lend-it`: the `help` really shows the other change (l1). The loop owns the list and frees it (t1).
- `where-a-borrow-ends`: the sentence about loops is right (w4). A reference that is created anew in each round is no problem (w5).
- `repair-the-overlap` and `why-it-helps`: hint 3 followed literally, with both stars taken away, gives 21 and `[41, 25, 20]` (p1). Hint 2 and the third solution work too (p3, p4). What counts as right is clear for every allowed input.
- `return-what-lasts`: both ways of following hint 3 compile, `&names[0]` alone (r1), and only exchanging the clone and keeping `&name` (r4). The task is clear.
- `borrowing-quiz`, `new-or-lent`: right, and only one answer fits.
- `why-refused` in both units, and `which-can-return`: right.
- `change-in-place`: apart from finding 6, the task and all four hints are clear and lead to a right answer (x1).
- Diagrams: length 2 and capacity 2 become 3 and 4 (v1). In my run that small block got longer in place, and a larger one moved (z5), so "In the picture" and "sometimes the block can just get longer" are right. `text` holds the address of `word` and takes 8 bytes (z2). `kept` without a value in line 2 is right.
- borrowing.json: the `why`, `explain`, `tradeoff` and `mustReject` texts of the changed units are right. I rebuilt the rejected answers that name an error code from their descriptions, because the files themselves are not in the folder. The codes match: E0368, E0594, E0499, E0308, E0507, E0515, E0506, and E0596 on top of E0502.
