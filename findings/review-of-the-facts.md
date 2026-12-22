# Review of the module Borrowing and of its error notes

Checked with rustc 1.100.1, `--edition 2024`, on Linux. Test programs are in `/tmp/blind5/facts/lab` (names in brackets are files in `lab/t`).

**Results that match.** All 19 programs in the module build or fail as stated, with the stated output or error code. All solutions pass their tests. All wrong answers are caught by the test or code that is named. The wrong answers of *Make two borrows clash* behave as described. All 10 examples in the error notes give their code. Not checked: `trials.rs`, because the files are not in the folder; and memory behaviour on a Mac.

Findings are in order of weight. Inside a group, the first ones matter most.

---

## A. Worth changing

### 1. Error note E0369: the star does not help with texts
- **Where:** `borrowing-error-notes.json`, `E0369.note`
- **Words:** "If the message shows a type with an `&`, one of them is a reference. Put a star in front to reach the value behind it, as in `*level + 1`."
- **Mark:** **false** for texts, right for numbers
- **What is wrong:** Joining two texts with `+` is a very common way to get E0369, and that message shows `&str` or `&String`. The star makes it worse.
- **Confirmed:**
  - `a + b` with two `&str`: "cannot add `&str` to `&str`". With `*a + b`: again E0369, "cannot add `&str` to `str`" [e0369_str, e0369_str_star].
  - `text + "!"` with `text: &String`: E0369. With `*text + "!"`: E0507 [e0369_string, e0369_string_star].
- **Replacement:** "These two values cannot be combined or compared like this. If one of them is a number behind a reference, such as `&mut i32`, put a star in front: `*level + 1`. If they are texts, the star does not help. Build the new text with `format!("{a}{b}")`."

### 2. Error note E0368: the same problem with `+=`
- **Where:** `E0368.note`
- **Words:** "You tried to add to a reference, or something like it. The number is at the other end. Put a star in front to reach it, as in `*level += 1`."
- **Mark:** **false** for texts, `bool` and lists
- **What is wrong:** `let mut a = "x"; a += "y";` gives E0368 too. There is no number, and `*a += "y"` gives E0368 again. `v += 2` on a `Vec` and `flag += 1` on a `bool` also give this code, and no reference is involved.
- **Confirmed:** [e0368_str, str_star, e0368_vec, e0368_idx]. `let mut a = String::from("x"); a += "y";` works [string_type_fix].
- **Replacement:** "`+=` (or `-=`, `*=`) does not work on the type on the left. If that is a reference to a number, such as `&mut i32`, the number is at the other end. Put a star in front: `*level += 1`. If it is a text in quotes (`&str`), make it a `String` first: `String::from("…")`."

### 3. Error note E0106: also given for structs and for two references
- **Where:** `E0106.note`
- **Words:** "A function gives back a reference, but Rust cannot tell which value it leads to. If the function makes the value itself, let it return the value, without the `&`."
- **Mark:** **false** for structs, **unstated condition** for functions
- **What is wrong:**
  - `struct Player { name: &str }` gives E0106, and there is no function.
  - With two references coming in, the first sentence is right, but the note offers no way out.
  - For `fn greeting() -> &str { "hello" }`, "without the `&`" gives `-> str`, which does not compile.
- **Confirmed:** [e0106_struct, two_in, e0106_opt, e0106_lit, e0515_str_follow]
- **Replacement:** "There is an `&` in a type, and Rust cannot tell whose value it leads to. If a function makes the value itself, let it return the value: `String` and not `&String` or `&str`. In a `struct`, use a type that owns its value, such as `String`. If a function takes several references and gives one back, it has to say which one. The `help` in the message shows how, with `<'a>`."

### 4. `no-reference-outlives`: "Whatever came in as a reference can go out as one"
- **Where:** prose under "Out of a function"
- **Words:** "It can, if the value lives outside of the function. Whatever came in as a reference can go out as one:"
- **Mark:** **unstated condition**
- **What is wrong:** It works as written only if exactly one reference comes in. With two, the function does not compile, even if it clearly returns the first one. A learner who tries the obvious next function (the longer of two texts) gets E0106, which the text does not prepare them for.
- **Confirmed:** `fn longer(a: &String, b: &String) -> &String` and `fn pick(names: &Vec<String>, other: &String) -> &String { &names[0] }` both give E0106 [two_in, two_in_first].
- **Replacement:** "It can, if the value lives outside of the function. A reference that came in can go out again:" and after the program: "If two references come in, Rust also wants to know which of them the result belongs to. That needs a notation that comes later in the course." (Check that it does.)

### 5. `readers-or-one-writer`: "In Rust, such a program does not compile"
- **Where:** second callout (contrast)
- **Words:** "In most high-level languages, you can change a list while something else is going through it. Then you get an error while the program runs, or some values are skipped, or it happens to work. In Rust, such a program does not compile."
- **Mark:** **unstated condition**
- **What is wrong:** It is true for `for depth in &depths`. It is not true for a loop over positions, and module 3 taught exactly that loop (`for i in 0..depths.len()`). For the refused loop, the compiler's own `help` even says "consider using an index-based loop instead". Both faults that the callout ascribes to other languages then come back.
- **Confirmed:** `for i in 0..depths.len() { if depths[i] == 7 { depths.remove(i); } }` compiles and panics with "index out of bounds". The `while` version compiles and skips a value: `[4, 7, 7, 9]` becomes `[4, 7, 9]` [list_positions_change, list_positions_skip, for_list_push].
- **Replacement for the last sentence:** "In Rust, `for depth in &depths` borrows the list until the loop is over, so a program that changes the list inside it does not compile. A loop over positions, `for i in 0..depths.len()`, does not borrow the list in between. There you still have to be careful yourself."

### 6. `do-these-clash`: "It would, if it compiled"
- **Where:** option "It prints `21 of 2`", `why`
- **Words:** "It would, if it compiled. But one of the two variables still borrows from the list when it changes."
- **Mark:** **misleading**; it contradicts the lesson just before it
- **What is wrong:** `vec![21, 22]` is full, so `push(23)` needs a larger block. The lesson has just shown that reading the old reference then is a use after free. So nobody can promise `21`.
- **Confirmed:** same program with a raw pointer. With an allocator that moves the block and overwrites the old one, it printed `1556419661 of 2` [grow_moving]. With the normal one on Linux it printed 21 [grow_addr].
- **Replacement:** "`count` is 2, that is right. But `next` still borrows from the list when it changes, so the program is not even made. And if it were, the list might have moved, and nobody knows what `next` would lead to."

### 7. `lend-to-change` and `change-in-place`: after `for depth in depths`, `depths` is used up
- **Where:** `lend-to-change`, prose after `double_all`; `change-in-place`, prompt ("Useful to know")
- **Words:** "It is the same as before: … In `double_all`, `depths` already is a reference, so nothing is added." and "`depths` is a reference already, so `for depth in depths` gives you a mutable reference to one number after the other."
- **Mark:** **unstated condition**
- **What is wrong:** It is not the same as before. A `&Vec` can go through two loops. A `&mut Vec` is moved into the first loop, and any later use of `depths` in the function is E0382, "borrow of moved value: `depths`". That happens as soon as a learner adds a `println!("{depths:?}")` below the loop to see what is going on. The learner only knows E0382 as "the owner gave the value away", and this module says that a reference is not an owner.
- **Confirmed:** [mutref_loop_twice] gives E0382, [sharedref_loop_twice] works, `for depth in &mut *depths` works [loop_twice_fix].
- **Replacement (lesson):** add "One thing is different. A mutable reference cannot be copied, because there may be only one. So the loop uses up `depths`, and after it you cannot use `depths` again in this function. The list itself is still there, in `main`. If you need `depths` after the loop, write `for depth in &mut *depths`."
- **Replacement (prompt):** add "After the loop, `depths` is used up, so do everything else with it before that."

### 8. `readers-or-one-writer`: the numbers do not always move
- **Where:** diagram step "The list grows", and the prose after it
- **Words:** "`depths.push(9)` finds the block full. The numbers move to a larger block, and the old one is freed." and "Reading `first` now would be a use after free."
- **Mark:** **unstated condition**
- **What is wrong:** Modules 3 and 4 say that a block is sometimes just made longer. Here it is told as a fact. For exactly this program, it is not what happened here.
- **Confirmed:** `vec![4, 7]` then `push(9)`: capacity goes from 2 to 4, and the address stayed the same in 1000 of 1000 tries. It does happen too: a list that grew to 10,000 numbers, with other blocks made in between, got a new address each time it grew [grow_addr]. The proof file only checks the capacity.
- **Replacement (note):** "`depths.push(9)` finds the block full and needs a larger one. In the picture, the numbers move to a new block, and the old one is freed. `depths` knows the new address. Nobody told `first`."
- **Replacement (prose):** "Reading `first` now would be a use after free. You know it from *Who gives it back?*. It does not happen every time, because sometimes the block can just get longer. That makes it hard to find. A single harmless `push` was enough to cause it."

### 9. `repair-the-overlap`, hint 3: followed literally, it gives a new error
- **Where:** hint 3; also the title/`tradeoff` of "Copy the number", and the `followUp` question
- **Words:** "Without the `&`, `let leader = scores[0];` copies the number."
- **Mark:** **unstated condition**
- **What is wrong:** `leader` is then a number, so `*leader / 2` and `*leader - start` no longer compile. The learner gets two errors with a code that the module never mentions. The notes file that I was given has no note for it.
- **Confirmed:** two times E0614, "type `i32` cannot be dereferenced" [hint_copy]. Without the stars it works [hint3_full].
- **Replacement (hint):** "Another way: do you need a reference at all? Without the `&`, `let leader = scores[0];` copies the number. Then `leader` is no reference any more, so take away the two stars as well."
- Consider a note for **E0614**: "You put a star in front of something that is not a reference. Take the star away."

### 10. `where-a-borrow-ends`: "the last line that needs it" is not true in a loop
- **Where:** last step (line 10), the rule in bold; also step line 5 ("No line below needs…")
- **Words:** "**A loan lasts from the line that creates the reference to the last line that needs it.**"
- **Mark:** **unstated condition**
- **What is wrong:** In a loop, a line further up can still need the reference, because it comes round again. The learner searches below the `push`, finds nothing, and the rule says that it should compile.
- **Confirmed:** `let first = &depths[0]; for _ in 0..2 { println!("{first}"); depths.push(9); }` gives E0502. "Later used here" points to the line **above** the `push` [loop_borrow].
- **Replacement:** add "In a loop, a line further up counts too, if the next round needs the reference again."

### 11. `where-a-borrow-ends`: "Three of the loans"
- **Where:** last step (line 10)
- **Words:** "All four variables go out of scope. Three of the loans were over long before that."
- **Mark:** **misleading**
- **What is wrong:** There are four variables, but only three loans (`first`, `last`, `newest`). "Three of the loans" says that there is a fourth one that lasts until the end.
- **Confirmed:** the chart has three; `depths` can be read after line 8 and changed after line 5 [read_after8, push_after5].
- **Replacement:** "All four variables go out of scope. The three loans were over long before that."

### 12. `lend-to-change`: "Only a call with a dot does not show it"
- **Where:** callout (contrast)
- **Words:** "In Rust, both work the same way, and you can see it in the call. If you pass a variable of your own without `&mut`, the function cannot change it. Only a call with a dot does not show it"
- **Mark:** **unstated condition**
- **What is wrong:** A variable that already is a `&mut` reference is passed on without `&mut`, and the function does change the number. "Of your own" may be meant to exclude that, but the "Only" rules it out again.
- **Confirmed:** `let r = &mut tide; raise(r, 5);` changes `tide` to 8, and so does `raise(level, 1)` inside a function with `level: &mut i32` [pass_on].
- **Replacement:** "… If you pass a value of your own without `&mut`, the function cannot change it. There are two cases where the call does not show it. A variable that already is a mutable reference, like `level` in `raise`, is passed on as it is. And a call with a dot borrows by itself: `text.push('!')`."

### 13. `return-what-lasts`, wrong answer "Taking the name out of the list": wrong reason
- **Where:** `mustReject`, `why`
- **Words:** "The list was only lent, so nothing can be moved out of it. Lend the name, or make a copy."
- **Mark:** **misleading**
- **What is wrong:** The learner concludes that `names[0]` would work with a list of their own. It does not. The message does not mention lending either.
- **Confirmed:** the message is "cannot move out of index of `Vec<String>`". `fn first(names: Vec<String>) -> String { names[0] }`, which owns the list, gives the same error [owned_index].
- **Replacement:** "`names[0]` would leave a hole in the list, and Rust does not allow that, not even in a list of your own. Lend the name, or make a copy."

### 14. Error note E0515: the advice does not fit `&str`
- **Where:** `E0515.note`
- **Words:** "Return the value itself: take away the `&`, here and in the type after `->`."
- **Mark:** **unstated condition**
- **What is wrong:** With `-> &str`, the most common way to write this later on, that gives `-> str` and error E0277, "the size for values of type `str` cannot be known". With `big.as_str()`, `big.trim()` or `v.iter()`, there is no `&` in the line to take away.
- **Confirmed:** [e0515_str, e0515_str_follow, e0515_asstr, e0515_trim, e0515_iter]
- **Replacement:** "You return a reference to something that belongs to the function. It is freed when the function ends. Return the value itself: take away the `&` (or `.as_str()`) in the last line, and write the type without a reference after `->`. For a text, that is `String`, not `&String` or `&str`."

### 15. Error note E0502: loops and calls
- **Where:** `E0502.note`
- **Words:** "The full message shows three places: where the loan starts, where it clashes, and where it is needed again (“later used here”). Move that last use up, or copy what you need before the change."
- **Mark:** **unstated condition**
- **What is wrong:** The usual case outside this module is `for x in &list { list.push(…); }`. There the first and the third place are the same word, and there is nothing to move up. In `add(&mut v, &v[0])` the message says "later used by call".
- **Confirmed:** [for_list_push, e0502_self, e0502_call]. Going through a clone works [loop_clone].
- **Replacement:** add "If the loan belongs to a `for` loop, it lasts until the loop is over. Then go through a clone, or collect the changes and make them after the loop."

---

## B. Small, but easy to fix

### 16. `lend-to-change`: when you need the star
- **Words:** "When do you need the star? …" (four bullets)
- **Mark:** **unstated condition**
- Calculating is missing. *Lend it instead* says that you can add such a reference "to a sum as if it were the number itself". That holds for `&` and not for `&mut`: `level * 2` and `sum += depth` do not compile there (E0369, E0277) [mut_arith, mut_arith2]. With `&i32` it works [shared_arith].
- **Replacement:** add a bullet: "To calculate with a number behind a `&mut`: `*level * 2`. With a plain `&`, it also works without the star."

### 17. `repair-the-overlap`, solution "Copy the number"
- **Words:** "This works for small values."
- **Mark:** **misleading**. Size does not matter, only `Copy`. An array of 1000 numbers can be copied out of a list like this [copy_big]; a `String` of one letter cannot.
- **Replacement:** "This works for every type that is `Copy`. A `String` is not, so it cannot be copied out of a list like this."

### 18. `repair-the-overlap`, solution "Look again afterwards"
- **Words:** "That is fine as long as the `push` does not change what is in first place."
- **Mark:** **misleading**. It sounds as if `push` might do that. `push` only adds at the end.
- **Replacement:** "That is fine here, because `push` only adds at the end, so the leader is still in first place."

### 19. `readers-or-one-writer`: "one rule"
- **Words:** "References come with one rule."
- **Mark:** **nitpick**. Later, in *No reference outlives its value*, there is a second rule, also in a rule box: "A value has to live at least as long as every reference to it is needed."
- **Replacement:** "References come with two rules. This is the first, and you will understand it best if you first see what goes wrong without it."

### 20. `no-reference-outlives`: "The second way"
- **Words:** "There is a second way in which a reference could go wrong" and later "The second way looks more innocent."
- **Mark:** **nitpick**. Two different "second ways" in one lesson.
- **Replacement for the later one:** "You can also make one with a function, and that looks more innocent."

### 21. `lend-to-change`: what the message says
- **Words:** "The compiler says that `text` is behind a `&` reference."
- **Mark:** **nitpick**. It says "cannot borrow `*text` as mutable, as it is behind a `&` reference" and "`text` is a `&` reference". The star is not explained until later in the unit, so the learner stumbles over it here.
- **Replacement:** "The compiler says that `*text` is behind a `&` reference. `*text` is its name for the value that `text` leads to."

### 22. `change-in-place`, wrong answer "Borrowing the list only to read"
- **Words:** "`&` in the loop gives shared references, and nothing can be changed through them."
- **Mark:** **nitpick**. The file has `for depth in &*depths`. What a learner writes is `for depth in &depths`, and that is another error: E0277, "`&&mut Vec<i32>` is not an iterator" [amp_depths].
- **Replacement:** "`&*depths` lends the list for reading, so each `depth` is a shared reference, and nothing can be changed through it."

### 23. `change-in-place`, solution "Use what is there already"
- **Words:** "`std::mem::swap` exchanges two values of any type"
- **Mark:** **nitpick**. Both need the same type; an `i32` and an `f64` give E0308 [swap_types].
- **Replacement:** "`std::mem::swap` exchanges two values of the same type, whatever that type is"

### 24. `borrowing-quiz`, `keep-the-list`, option `for name in *names`
- **Words:** "`names` is the list itself, so there is no reference to follow. This does not compile."
- **Mark:** **nitpick**. It does not compile, but not for that reason. The star works on a `Vec`, and the message is "`[String]` is not an iterator" [star_names].
- **Replacement:** "The star is for following a reference, and `names` is the list itself. A loop cannot go through what you get, so this does not compile."

### 25. `no-reference-outlives`: "a reference never keeps anything alive"
- **Words:** "In Rust, a reference never keeps anything alive."
- **Mark:** **nitpick**. `let kept = &String::from("hey");` compiles, and the text lives until the end of the block, only because of that `let` [extend, temp_life].
- **Replacement:** "In Rust, a reference to a variable never keeps its value alive."

### 26. Error notes E0499 and E0597: small gaps
- **Mark:** **nitpick**
- E0499, "Finish with the first before you create the second": in `for … { all.push(&mut n); }` there is only one place, and the message says "in the previous iteration of the loop". In `swap(&mut v[0], &mut v[1])` it says "later used by call" [e0499_loop, e0499_call]. Add: "In a loop, the first one can come from the round before."
- E0597, "Create the value further out": in a loop that collects references (`names.push(&s)`), the way out is to store the value itself, `names.push(s)` [e0597_order2, names_store]. With a thread, a longer life in `main` does not help [e0597_static]. Add: "Or keep the value itself and not a reference to it."

### 27. `lend-it`: "had to take it"
- **Words:** "In the module Ownership, a function that wanted to look at a `String` had to take it."
- **Mark:** **nitpick**. Module 4 shows a solution called "Let banner borrow the name", and uses `push_str(&name)`.
- **Replacement:** "In the module Ownership, most functions that wanted to look at a `String` took it."

---

## C. Looked at, not worth changing
- "Whoever has a shared reference can rely on it: the value does not change under their eyes." `Cell` is an exception (confirmed), but it would only confuse here.
- "At any moment … Never to both": `depths.push(depths.len() as i32)` compiles, but the length is read before the `push` begins.
- "This is what most Rust programmers would write" (`return-what-lasts`): Clippy prefers `&[String]` to `&Vec<String>`, but the task fixes the parameters.
- The line of `kept` in the loan chart starts at line 5, although `let kept;` is on line 2. It has no value before line 5.

## D. Units without findings
- **`loan-step-by-step`**: addresses, lengths, capacities, the 8 bytes of `text`, and one block taken and freed once at the end were all checked with a counting allocator [mem_loan].
- **`read-without-taking`**: hints lead to the solution; all wrong answers fail for the reason given.
- **`one-line-moved`**
- **`rejected-line-by-line`**: the message shows lines 2, 4 and 5 as the diagram does.
- **`make-them-clash`**: both hints lead to E0502; E0499, E0506 and E0596 + E0502 as described.

Units with findings: `lend-it` (27), `lend-to-change` (7, 12, 16, 21), `change-in-place` (7, 22, 23), `readers-or-one-writer` (5, 8, 19), `where-a-borrow-ends` (10, 11), `do-these-clash` (6), `repair-the-overlap` (9, 17, 18), `no-reference-outlives` (4, 20, 25), `return-what-lasts` (13), `borrowing-quiz` (24).
Error notes with findings: E0106, E0368, E0369, E0499, E0502, E0515, E0597. Without: E0505, E0506, E0594.
