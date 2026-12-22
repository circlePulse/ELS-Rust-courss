# Review of the module Borrowing

Compiler: rustc 1.100.1, `--edition 2024`. Every program in the module gives the result or the error code that the text claims. All 20 answers were found from the text alone, and none changed after compiling. No right option is false and no wrong option is true under a fair reading. All coding tasks were solved, and the examples in the text match.

`answers.txt` is in course order. Two ids occur twice in the module, so they are twice in the file: `what-happens` (first `do-these-clash`, then `one-line-moved`) and `why-refused` (first `readers-or-one-writer`, then `no-reference-outlives`).

The findings are ordered by unit. The ones with the most weight are 5, 6, 9, 13, 15 and 17.

---

## `lend-it`

### 1. text, "Make only one of the two changes first" — **nitpick**

> Make only one of the two changes first, and read what the compiler says. Then make the other one as well.

If the learner starts with the call, the compiler says `help: consider removing the borrow`, which leads back to the start. If they start with the function, it says `help: consider borrowing here`, which leads on.

Confirmed: compiled both halves, E0308 each time, with these two help lines.

Replacement: "Change the first line of the function first, and read what the compiler says. Its `help` shows you the other change."

### 2. text, "moves the list into the loop" — **nitpick**

> `for depth in depths` moves the list into the loop, and afterwards it is gone.

Module 3 (`a-list-that-grows`) promises that Ownership explains why the loop uses the list up. The text of module 4 has no word about loops, so this half sentence is the only explanation the learner ever gets.

Confirmed: searched module 4 for "loop", no hit.

Replacement: "`for depth in depths` takes the list, just as `let other = depths;` would. From then on the loop owns it, and frees it when it is done. Lend it, and it stays:"

Questions `still-there`, `who-frees-it`: no findings.

---

## `loan-step-by-step`

### 3. whole trace — **nitpick**

The lesson just before it already draws "Before the call", "During the call" and "After the call", for the same text `hey` and the same function under another name (`measure`, now `size`). New in the trace are only two facts: the reference takes 8 bytes, and the dot follows it. The word *loan* also appears here for the first time and is never tied to *borrow*.

Confirmed: compared the two sets of steps.

Replacement: let the trace show something the lesson does not, for example `size(&word)` called twice in a row, so that the learner sees that a second loan is no problem after the first. And add in `lend-it`, after "`word` is lent": "We call this a loan."

---

## `read-without-taking`

No findings in the task: all three functions are clear for every input that the text allows. Its "Useful to know" matters for finding 6.

---

## `lend-to-change`

### 4. "When do you need the star?" — **not taught yet**

> Not before a dot. `text.push('!')` and `list.len()` follow the reference by themselves.

Square brackets are missing. `scores[0]` with `scores: &mut Vec<i32>`, and `names[0]` with `names: &Vec<String>`, are used in `rejected-line-by-line`, `repair-the-overlap`, `no-reference-outlives` and `return-what-lasts`, and also in several solutions. A learner who takes the list literally writes `(*scores)[0]`, or wonders why it works without. Calculations are missing too: `sum += depth` had no star, `*leader / 2` has one.

Confirmed: `&scores[0]` and `&names[0]` compile through a reference. `d * 2`, `d / 2` and `s += d` compile with `d: &i32`. `d > 5` does not (E0308).

Replacement: "Not before a dot or square brackets. `text.push('!')`, `list.len()` and `list[0]` follow the reference by themselves." And one more point: "In a calculation it works with or without the star: `*level / 2` and `level / 2` give the same."

### 5. closing box — **wrong**

> In Rust, both work the same way, and you can see it in the call. [...] Only a call with a dot does not show it

There is a second call that does not show it: one that passes on a mutable reference you already have. This comes up as soon as a learner writes a helper function, which module 2 invites them to do. The text never says how to pass a reference on, and the obvious guess `raise(&mut level)` is refused.

Confirmed: `fn twice(level: &mut i32) { raise(level); raise(level); }` compiles and changes the caller's number, with no `&mut` in the call. `raise(&mut level)` in the same place gives E0596.

Replacement for the last two sentences: "If you pass a variable that holds the value itself, without `&mut`, the function cannot change it for you. Two calls do not show it. One is a call with a dot: `text.push('!')` borrows `text` for changing by itself. The other passes on a mutable reference that you already have: if `level` is a `&mut i32`, you write just `raise(level, 2)`."

### 6. "Change every value in a list" — **not taught yet**

> In `double_all`, `depths` already is a reference, so nothing is added.

together with `read-without-taking`:

> `words` is a reference already, so `for word in words` goes through the list without using it up.

From these two the learner concludes: a reference in a `for` is not used up. For a mutable reference that is false. After `for depth in depths`, `depths` cannot be used any more. Whoever adds a `println!("{depths:?}");` below the loop, to see what happened, or a second loop, gets E0382 on a line that worked with `&Vec`. The help line of the message suggests `&mut *depths`, which nobody has explained.

Confirmed: with `depths: &Vec<i32>` it compiles, with `depths: &mut Vec<i32>` it gives `borrow of moved value: depths`.

Replacement, after "so nothing is added": "One difference: a shared reference is copied into the loop, but a mutable one moves, because there may only be one. So after this loop you cannot use `depths` again inside `double_all`. The list itself is fine, and `main` still has it. If you need it twice, go through the positions with `for i in 0..depths.len()`." The "Useful to know" in `change-in-place` is the third repetition of "is a reference already" and could carry this warning instead.

### 7. first error message — **nitpick**

> The compiler says that `text` is behind a `&` reference.

The message says ``cannot borrow `*text` as mutable, as it is behind a `&` reference``. The star is only explained further down.

Confirmed: compiled.

Replacement: add "(The star in the message is explained below.)"

Questions `read-the-first-line`, `set-to-zero`: no findings. All wrong options of `set-to-zero` are really wrong (E0308, E0070, and `let count = 0;` compiles and changes nothing).

---

## `change-in-place`

### 8. task text for `swap` — **ambiguous**

> If `a` leads to 3 and `b` leads to 8, then afterwards `a` leads to 8 and `b` leads to 3.

After a page of cables this reads like: plug the two references over. A learner who tries that writes `let old = a; a = b; b = old;` with `mut` parameters and gets `lifetime may not live long enough`. The compiler's own suggestion then compiles, and does nothing.

Confirmed: compiled both. After the suggested change the program still prints `3 8`.

Replacement: "**`swap`** exchanges two numbers of the caller. The references stay where they are, and the numbers behind them change places: if there is a 3 behind `a` and an 8 behind `b`, then afterwards there is an 8 behind `a` and a 3 behind `b`."

The rest of the task is clear for every input that the text allows.

---

## `readers-or-one-writer`

### 9. text and Q `why-refused` — **not taught yet**

> `first` is a reference to the first number and is still needed. Does the compiler allow `push`?

The right option says "`first` borrows it for reading", where *it* is the list. The lesson never says that a reference to **one number** lends the **whole list**. A careful learner has a good case for "Yes, because `push` only touches the end of the list": `first` borrowed a number, and `push` does not touch that number. The first clear sentence ("`first` borrows from the list") comes one unit later.

Confirmed: `&mut v[0]` and `&mut v[1]` at the same time give E0499. `v[1] = 9` while `&v[0]` is needed gives E0502. So the compiler does treat it as a loan of the whole list, and the text should say so.

Replacement, after "It takes all three to make a mistake.": "`first` leads to only one number, but `&depths[0]` lends the whole list. The compiler does not keep track of single places."

### 10. "A second writer is a problem" — **unclear**

> because either of them could move the values that the other one is working on

This does not fit the program below it. `one` and `two` both lead to `depths`, not to the values. That is what `lend-it` taught with the blue cable. If `one.push(9)` moves the values, `depths` knows the new address, and `two` finds it there. So the learner sees no danger in this program, and is right.

Confirmed: by the module's own diagrams; the compiler refuses it with E0499 all the same.

Replacement: "A second writer is not allowed either. Somebody who is changing a value has to be able to rely on nobody else changing it in between:"

### 11. Q `who-may-be-there` — **ambiguous** (small)

> Which of these are allowed at the same moment? [...] Two mutable references to `list`

A few lines above, the learner has swapped two lines and seen a program with `one` and `two`, both `&mut depths` and both in scope, compile and run. That a loan ends with its last use comes only in the next unit.

Confirmed: the swapped version compiles and prints `[4, 7, 9, 12]`.

Replacement: "`list` is a `Vec<i32>`. Which of these may there be at the same moment, if all of them are still needed? There can be more than one."

### 12. "References come with one rule." — **nitpick**

`no-reference-outlives` adds a second rule in the same kind of box ("A value has to live at least as long as every reference to it is needed").

Replacement: "References come with two rules. This is the first, and you will understand it best if you first see what goes wrong without it."

For the length of the options in `why-refused`, see finding 21.

---

## `where-a-borrow-ends`

### 13. last step — **wrong**

> All four variables go out of scope. Three of the loans were over long before that.

There are only three loans in this program (`first`, `last`, `newest`), and the chart shows three. "Three of the loans" says that there is a fourth, which was not over. That is the opposite of what the unit wants to show.

Confirmed: counted in the code and in the chart.

Replacement: "All four variables go out of scope. The three loans were over long before that."

### 14. introduction — **nitpick**

> Every variable has a line of its own that runs down along the code, and each loan is a stretch of it.

Everywhere else in the unit, *line* means a line of code ("No line below needs `first`", "the last line that needs it").

Replacement: "Every variable has a track of its own that runs down along the code, and each loan is a stretch of it."

---

## `do-these-clash`

No findings.

## `one-line-moved`

No findings.

## `rejected-line-by-line`

No findings of its own. `scores[0]` through a reference: see finding 4.

---

## `repair-the-overlap`

### 15. Q `why-it-helps` and hint 3 — **wrong**

> One way to repair this is to write `let leader = scores[0];`, without the `&`.

> Without the `&`, `let leader = scores[0];` copies the number.

That change alone does not repair it. The two stars in `*leader / 2` and `*leader - start` have to go as well. A learner who does what the hint says gets two new errors with a code they have never seen, and may think that the hint was wrong.

Confirmed: only the `&` removed: E0614 twice, `type i32 cannot be dereferenced`. With the stars removed as well, it gives `[41, 25, 20]` and 21.

Replacement for the hint: "Another way: do you need a reference at all? Without the `&`, `let leader = scores[0];` copies the number. Then `leader` is a number and not a reference, so take away the two stars too."
Replacement for the question: "One way to repair this is to write `let leader = scores[0];`, without the `&`, and to take away the two stars. Why does that help?"

The task itself is clear for every input that the text allows (also tried: one player, and a leader with 0 points).

---

## `no-reference-outlives`

### 16. chart, track of `kept` — **wrong** (small)

> kept: &String in scope from line 5 to 8

`let kept;` is in line 2. Module 4 says: "A variable is in scope from the line that creates it to the closing bracket of the block around it." So the track has to begin at line 2. It matters here, because the point of the picture is that `kept` stands outside and lives longer than `word` on both sides.

Confirmed: counted the lines of the program. Loan (5 to 7) and `word` (4 to 6) are right.

Replacement: `kept` in scope from line 2 to 8, borrowing from line 5 to 7. If the chart should show when it has a value, say so in the first step: "`kept` was created in line 2, but has no value yet."

### 17. "Out of a function" — **wrong**

> It can, if the value lives outside of the function. Whatever came in as a reference can go out as one:

With two references coming in, the same code is refused, although both values live outside. This is the first thing a learner tries who has just written `same_length(a: &String, b: &String)`.

Confirmed: `fn longer(a: &String, b: &String) -> &String` gives E0106, `missing lifetime specifier`.

Replacement: "It can, if the value lives outside of the function. What came in as a reference can go out as one:" and after the paragraph about `last`: "This works as long as only one reference comes in. If there are two, the compiler wants to know which of them the result is a loan from. How you tell it comes in a later module."

### 18. "The second way looks more innocent." — **ambiguous**

The unit begins with "There is a second way in which a reference could go wrong", and means dangling. Here "the second way" means the second way to *make* a dangling reference.

Replacement: "The next attempt looks more innocent."

### 19. Q `which-can-return` — **ambiguous** (small)

> Which of these functions can give back a reference to its result?

For the option "takes a `&String` and gives the same reference back", the result *is* the reference. A reference *to* it would be something else.

Replacement: "Which of these functions can hand out their result as a reference? There can be more than one."

Q `why-refused`: no finding except its length, see finding 21.

---

## `return-what-lasts`

### 20. hint 2 and hint 3 together — **unclear**

> If a function gives back a `String` and not a `&String`, the text moves to the caller.

> Do you need the clone at all?

A learner who follows both for `first` returns a `String` and leaves the clone out: `names[0]`. That is refused, and the compiler's help says to clone again, so they go round in a circle. That a `String` cannot be moved out of a list with `names[0]` has only been said in the note to a solution of `repair-the-overlap`, which not everybody opens.

Confirmed: E0507, `cannot move out of index of Vec<String>`, with a help line that puts the clone back.

Replacement for hint 3: "In `first`, the name exists already, in a list that belongs to the caller. So you can lend it: `&names[0]`, without a clone. A plain `names[0]` does not work, because you cannot take a text out of a list that is only lent to you."

The task is clear about what counts as right. Q `what-the-loan-costs`: no findings.

---

## `make-them-clash`

No findings. All three solutions give E0502 and nothing else. `depths[0] = 5;` with a later use of `first` does too.

---

## `borrowing-quiz`

### 21. length of the right options, also in earlier units — **nitpick**

In five questions with whole sentences as options, the right one is clearly the longest:

- `readers-or-one-writer` / `why-refused`: 85 characters, next 52. It is also the only "No".
- `repair-the-overlap` / `why-it-helps`: 65, next 47.
- `no-reference-outlives` / `why-refused`: 61, next 39.
- `borrowing-quiz` / `best-repair`: 55, next 44.
- `borrowing-quiz` / `earlier-capacity`: 59, next 39.

Confirmed: counted. In the other questions there is no such pattern.

Replacements for the two worst:

- `readers-or-one-writer` / `why-refused`: right option "No, because the list is still lent to a reader". And instead of "Only if `first` is marked `mut`": "No, because the new number could overwrite the first one".
- `no-reference-outlives` / `why-refused`: right option "`x` is gone, and a reference to it is still needed".

### 22. Q `best-repair` — **nitpick**

This is the third time for the same repair of the same kind of function: `loud` in the lesson, `label` in the exercise (also with `format!`), and now `greeting`. The right option repeats the sentence from the lesson almost word for word. It tests memory of the wording.

Replacement: ask for the choice instead. Show two functions, one that builds a text with `format!` and one that gives back `&names[0]`, and ask "Which of them has to give back a `String`?" with the options "Only the first", "Only the second", "Both", "Neither".

`which-are-allowed`, `message-to-cause`, `when-free-again`, `keep-the-list`, `who-changed`, `earlier-freed`: no findings. The code options, the four messages and the freeing order were checked with the compiler.
