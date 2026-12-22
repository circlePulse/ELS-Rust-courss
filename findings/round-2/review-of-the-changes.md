# Review of the changes in Ownership

rustc 1.100.1, edition 2024. Test programs are in /tmp/blind4/q/t and /tmp/blind4/q/cloakroom.
No changed sentence is plainly false. Findings 1 to 4 are worth fixing; 5 to 11 are small.

## list-twice: answer
From the text alone: b and c. Compiler: b and c compile and `depths` is usable afterwards; a and d give E0382. The key says the same. No option can be defended the other way, but see findings 2 and 6.

## Findings

### 1. `into-a-function` - misleading
Words: "a text can move from one frame to another."
Wrong: the text is on the heap and is never in a frame. Module 3 says so ("so it lives on the heap"), `watch-a-move` says "The text stays where it is", and module 3 uses "move" for a text that really is copied to a new address. Here only the pointer, the length and the capacity change frames.
Confirmed: d_excite.rs prints the same heap address for `word`, `text` and `louder`; only the addresses of the variables differ.
Replacement: "A call gets a frame of its own, and a variable in one frame can hand its text to a variable in another. Watch it change hands."

### 2. `copy-and-clone`, question `list-twice`, option c - not taught yet
Words: "`for depth in depths.clone()`"
Wrong: up to here only a `String` has been cloned. That a `Vec` has `.clone()` is first said in `cloakroom`, step inventory, hint 2 ("A `Vec` has `.clone()` too"). A careful learner has to guess here, and this is one of the two right answers.
Confirmed: searched COURSE.md for "clone"; option c compiles (lt_c.rs).
Replacement: add to "Lists move too", after "So `let b = a;` moves a list, and so does giving it to a function.": "`a.clone()` makes a second list, with a copy of every value."

### 3. `give-it-back`, second rule - ambiguous
Words: "Making a new text, for example with `format!` or `.clone()`, does not count, even if it says the same."
Wrong: `letter.push_str(&format!("\n{name}"))` makes a new text with `format!`, but adds it to the letter that was given and returns that letter. Module 3 (`build-text`) taught exactly this pattern. By the first sentence of the rule it is right, by the last it seems forbidden. mustReject only means a new text that is *returned*.
Confirmed: sign.rs. With spare room in the letter, this version returns the same block, like the `push_str` and `+` versions; `format!("{letter}\n{name}")` does not. The test file itself was outside my limits, so I did not run it.
Replacement: "Returning a new text instead, for example one made with `format!` or `.clone()`, does not count, even if it says the same."

### 4. `cleanup` - ambiguous
Words: "If the variable is called `first`, its name is `first.name`."
Wrong: "its name" reads as the name of the variable, which has just been given as `first`. It means the text stored in the value. Also, `first.name` does not occur in the program below, although the text says "Look at `main`"; it is needed only in the next unit.
Confirmed: by reading; the program has only `self.name`.
Replacement: "If that value is in the variable `first`, then `first.name` is the text in it. The next unit uses that."

### 5. `cleanup` - ambiguous (small)
Words: "If it gave its value away earlier, there is nothing to free, and you can use the variable again."
Wrong: read alone, it says that a moved variable can be used again, against `one-owner` ("From then on, the compiler does not let you use `a`"). It is only true once the new value is in.
Confirmed: reuse.rs: reading after `drop(a)` is E0382. noisy_assign.rs: after a new value it works, and nothing is freed at the assignment.
Replacement: "If it gave its value away earlier, there is nothing to free. Once it has the new value, you can use the variable again."

### 6. `copy-and-clone`, question `list-twice` - ambiguous (nitpick)
Words: "Which of these loops leave it usable?"
Wrong: in option a the loop does not touch `depths` at all; the `let` before it does. The `why` admits it: "The loop is not the problem here."
Replacement: "After which of these can you still use `depths`?" (the form `still-usable` already has).

### 7. `copy-and-clone`, `why` of option b - nitpick
Words: "This goes through numbers, and the list is only read."
Wrong: the values in the list are numbers too, so this does not say what is different. Module 3 calls them positions.
Replacement: "This goes through the positions, and the list is only read."

### 8. `copy-and-clone` - nitpick
Words: "and also a fixed text between quotes."
Wrong: the paragraph is about small values of a fixed size, so it sounds as if the letters are copied. Only their address and length are.
Confirmed: fixedtext.rs: both variables hold the same address, 16 bytes each.
Replacement: "and also a fixed text between quotes, where only its address and length are copied."

### 9. `cleanup` / `cleanup-order` - not taught yet (nitpick)
Words removed from `copy-and-clone`: "A type that you make yourself moves, ... unless you mark it as `Copy`."
Wrong: `cleanup-order` needs `keep(b)` to move a `Noisy`, and now nothing says that a `Noisy` moves. It can be guessed from the `String` in it and from `drop(first)`.
Confirmed: own.rs: even a type of your own with only an `i32` in it moves (E0382).
Replacement: add in `cleanup`, after the `first.name` sentence: "A `Noisy` moves, just like a `String`."

### 10. `use-after-move` - unclear (nitpick)
Words: "It has to work for any name, even an empty one, and the name stays exactly as it is."
Wrong: the task does not show what is right for an empty name. `banner` may be rewritten, so a learner may wonder about the spaces. The given code leads to `***  ***` with two spaces, and `Paid by ` with a space at the end.
Confirmed: rc.rs: all four solutions, written from their descriptions, give this.
Replacement: add "If the name is empty, the spaces around it stay."

### 11. `cloakroom`, intro - unclear (nitpick)
Words: "The curly brackets in its first line fetch all three at once."
Wrong: no three things have been mentioned yet; "Two rules for all three functions" comes later.
Replacement: "Its first line fetches your three functions at once, with their names between curly brackets."

## Checked, nothing to change

- `one-owner`: the message matches the description, including "borrowed" ("value borrowed here after move"). Printing only `b` works.
- `copy-and-clone`, the rest: E0382 as stated. The message does mention `.into_iter()` and does advise `&depths`. Without `vec!` the program prints 4, 7, 9 and "3 depths". Tuples and arrays: copied if everything in them is `Copy`, moved with a `String` inside. The number diagram is right.
- `into-a-function`, diagram: 4/4, then 5/8, as drawn. On this machine the block grew in place, which "drawn here as a new one" allows.
- `use-after-move`: every hint leads to a working answer; "Adding & to the call only" gives E0308.
- `give-it-back`: the hints work; forgetting `mut` gives E0596.
- `break-it`: the errors are as described. "One line earlier" is true if the solution replaces the last line. If it adds a line below it, it is two lines; I could not see the solution file.
- `ownership-quiz`: the new wording is clear, and the pairs and the `why` are right.
- `cloakroom`: "not yet implemented" appears as described, before and after step 1. All hints work, `(room, room.clone())` gives E0382, `room[number]` gives E0507, and the addresses show originals and copies where the text says so.
- `copy-or-move`, `cleanup-order`: only the order of the options changed.
- `watch-a-move`: only quotes changed. `after-the-call`: not changed.

## Not checked
The tests, trials, and solution and wrong-answer files that ownership.json names are not in /tmp/blind4. I wrote my own versions from their titles and descriptions.
