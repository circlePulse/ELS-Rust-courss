# Review of the module Ownership

How to read this: "confirmed" says what I did. Programs were compiled with rustc 1.100.1, `--edition 2024`. "Modules 1 to 3" means that I searched their text.

All 13 questions have the answer that the text leads to, and the compiler agrees wherever it can be asked. I found no wrong option that is true and no right option that is false. There is no finding marked **wrong**. The findings are ordered by unit. The ones that matter most are 5, 11, 15, 9 and 7, in that order. In answers.txt, `what-happens` stands twice, because two units use that id: the first is `after-the-call`, the second `copy-or-move`.

---

## `one-owner`

### 1. The start of the lesson: **nitpick** (repetition)

> When a program takes memory from the heap, somebody has to give it back. Give it back too early, and other code can read rubbish. Never give it back, and the program can keep growing. Give it back twice, and memory can get corrupted.
>
> Most high-level languages leave this to a garbage collector, a helper that looks for data the program can no longer reach. Rust has no garbage collector. It settles the question while compiling, with one rule.

This is the unit `who-gives-it-back` once more: the same three stories, the same garbage collector and the same promise of a rule. Only a quiz lies between them. The learner has to read two paragraphs before anything new comes.

Confirmed: by comparing the two texts.

Replacement for both paragraphs: "In module 3 you saw what goes wrong when nobody is clearly responsible for freeing a block. The compiler avoids that with one rule:"

### 2. `let b = a;` before anybody knows what `a` is: **unclear**

> So what should `let b = a;` do? If both variables owned the text, it would be freed twice. Rust avoids that by **moving** ownership from `a` to `b`. From then on, the compiler does not let you read `a`.

`a`, `b` and "the text" only appear in the program below. As it stands, the sentence is about every `let b = a;`, and that is not true for numbers. "Read" is also narrower than it is: `a` cannot be given away a second time either. The next unit says "use", which is right.

Confirmed: `let a = 5; let b = a; println!("{a} {b}");` compiles. Moving a `String` twice gives E0382.

Replacement: "Say `a` is a `String`. What should `let b = a;` do? If both variables owned the text, it would be freed twice. Rust avoids that by **moving** ownership from `a` to `b`. From then on, the compiler does not let you use `a`."

### 3. The word *borrow* in the message (also quiz, `read-the-error`): **not taught yet**

> The full message reads like a short story: where `a` was created, where its value moved away, and where you tried to use it again.

The first line of the message that the learner is told to read is `borrow of moved value: `a``. The mark says `value borrowed here after move`. No unit up to here says what *borrow* means, and the module never does. The quiz then quotes `borrow of moved value: token`. The question can still be answered from "moved value", so this does not spoil it, but the learner meets an unknown word in every E0382.

Confirmed: the message from the compiler. "Borrow" occurs once in modules 1 to 3, as the name of a later module.

Add after "You will meet error E0382 often.": "The message says that `a` was *borrowed*. Here that only means that `println!` wanted to read it. The next module is about borrowing."

Question `who-frees`: no findings.

---

## `watch-a-move`

No findings in the content. The line numbers, lengths, capacities (2, then 8) and the output are right.

### 4. The last picture (also `into-a-function`): **nitpick**

> `a` gave its value away, so it has nothing to free.
> `a: String [len 2, cap 2] (dropped)`

The text says that nothing happens to `a`. The picture gives it the same mark as `b`, which is freed. In the lesson `cleanup`, that mark means "freed". The same goes for `word` in the last step of `into-a-function`. I only see the text form of the picture. If the app does not show a difference between the two, keep `a` and `word` marked as *moved* to the end.

---

## `after-the-call`

No findings. Confirmed: E0382, nothing is printed. That a call moves its argument has not been said yet, but it is a fair thing to predict from `let b = a;`.

---

## `copy-and-clone`

### 5. Lists are missing (also quiz, `which-are-copy`, and the promise in module 3): **not taught yet**

> A `String` is not `Copy`.

The module never says that a `Vec` moves. Three places need it:

- Module 3, `a-list-that-grows`, says about `for depth in depths`: "the list is used up, and you cannot use `depths` again. A later module, Ownership, explains why". Ownership does not mention `for` at all.
- Quiz, `which-are-copy`, has the option "`Vec<i32>`, a list of whole numbers that can grow". The learner has read that whole numbers are copied, and nothing about lists. The answer can be worked out from "owns nothing on the heap", but no unit says it.
- The project needs a list that owns its items, and `push`, which takes ownership. The lesson only says "The owner is usually a variable."

Confirmed: searched the module for `for … in` and `Vec`. The first `Vec` is the quiz option. Using a `Vec` after `let y = x;` or after `for d in depths` gives E0382.

Replacement: "A `String` is not `Copy`, and neither is a `Vec`. Both have a block on the heap, so `let b = a;` moves them. A `Vec` also owns the values in it. That is why a list is used up after `for depth in depths`: the loop takes over the list and hands out its values one by one."

### 6. Arrays are missing, types of your own are too early: **unclear**

> They include whole numbers, floating-point numbers, `bool` and `char`. A type that you make yourself moves, even if it holds only a number, unless you mark it as `Copy`.

The learner cannot make types yet, and does not know how to mark one. The sentence also seems to contradict the reason given just before it ("There is nothing to free, so two copies can do no harm, and Rust simply copies it"), and does not say why. What the learner does know is arrays. In module 2 they used one again after `for depth in depths` and passed one to `pick` twice. With a `Vec`, the same loop uses it up. Nobody explains the difference.

Confirmed: an array of numbers and a tuple of numbers can still be used after `let b = a;`. An array of `String`s cannot (E0382).

Replacement: "They include whole numbers, floating-point numbers, `bool` and `char`. An array or a tuple is copied as well, if everything in it is `Copy`." Move the sentence about your own types to the module that introduces them.

Question `still-usable`: no findings.

---

## `copy-or-move`

No findings. Confirmed: it prints `Total: 20 becomes 40`.

---

## `use-after-move`

No findings in the task. It is clear what counts as right for any name, also an empty one. I tried all four ways that the hint lists, and they give the right text. Question `clone-cost`: no findings.

---

## `into-a-function`

### 7. The capacity jumps from 3 to 8 (step for line 3): **unclear**

> There was no room for one more letter, so the text needs a bigger block, drawn here as a new one. Rust asks for some spare room, to avoid doing this for every letter.
> `louder: String [len 4, cap 8]`

Module 3 said "asks for twice the room" and "the room doubles each time". A learner who remembers that expects 6. The picture is right, but it goes against the only rule they know, and no reason is given. (A growing `String` never asks for fewer than 8 bytes.)

Confirmed: `String::from("hey")` has capacity 3, and 8 after the `push`. A word of 4 letters goes from 4 to 8, a word of 5 from 5 to 10.

Replacement: use a word with four letters, such as `String::from("ahoy")`. Then the capacity goes from 4 to 8, just as in module 3, and the text of the step can stay. The labels become "4 bytes", "8 bytes, 5 in use", the lengths 4 and 5, and the output `ahoy!`. If the word has to stay, add: "It never asks for fewer than 8 bytes."

### 8. The first sentence: **nitpick** (repetition)

> Every function call gets its own part of the stack, called a frame.

Module 3 has a whole unit about this. Replacement: "A call gets a frame of its own, and a text can move from one frame to another. Watch it change hands."

---

## `give-it-back`

### 9. "The letter you were given": **ambiguous**

> The text you return has to be the letter you were given, with the name added to it. A new text that says the same does not count.

Module 3 and the unit just before this one show that a growing text is copied to a new block and the old one is given back. So a careful learner can ask whether `push_str` makes "a new text" too. The exercise before this one, `use-after-move`, uses `format!`, which is the obvious first try here and gives the right words. The rule should say by name that it does not count.

Confirmed: with a full letter, the text was at a new address after `push_str` in two of my three cases. With spare room it stayed where it was. With `format!` it was always somewhere else.

Replacement: "Add to the letter you were given, and return that one. It may need a bigger block on the way, and that is fine. Making a new text, for example with `format!` or `.clone()`, does not count, even if it says the same."

### 10. Hint 1: **nitpick**

> You own `letter`, so you may change it. First move it into a variable that is marked `mut`.

The task already says this, code included ("as in `let mut signed = letter;`"), so the hint gives nothing new. Remove that bullet from *Useful to know*, and the hint has something to tell.

---

## `cleanup`

### 11. `Noisy { name: … }` (also `cleanup-order`): **not taught yet**

> The first half of the next program makes a type that prints a line when one of its values is freed. You do not need to understand that part yet. Look at `main`:

The `main` that the learner is told to look at begins with `let first = Noisy { name: String::from("first") };`. Nobody has explained how to read that. After "curly brackets are a block" and `name: String` for parameters, it is a puzzle. `cleanup-order` uses it three times, together with `a.name` and `item.name`, which are new as well. The question `which-order` can be answered without them, but the learner has to guess that.

Confirmed: modules 1 to 3 have no `struct`, no value of that shape and no `.name`. The nearest thing is `boat.0` for a tuple.

Add after "Look at `main`": "`Noisy { name: String::from("first") }` makes one value of that type, with a name in it. If the variable is called `first`, you reach the name with `first.name`."

Question `what-drop-does`: no findings.

---

## `cleanup-order`

No findings of its own, see 11. Confirmed: b, then c, then a.

---

## `break-it`

### 12. The first solution has no explanation, and the task is a step back: **nitpick**

> After solving, the app shows a solution called "Print the variable that was moved":

After the colon there is nothing. All other solutions have a sentence. Suggestion: "The smallest change. `ticket` gave its value away one line earlier."

The program is also the one from the first lesson with other names, and there the learner repaired exactly this error. After `use-after-move`, `sign` and the order of freeing, causing it is very easy. It would fit better right after `watch-a-move`.

What counts as right is clear. Three natural tries (print `ticket`, move it twice, use `holder` after `drop`) give only E0382. `ticket.push('x')` also gives E0596, because `ticket` is not `mut`, and the task rules that out clearly.

---

## `ownership-quiz`

### 13. `what-it-does`: **nitpick**

> `a` is a `String`. Connect each line to what it does. Use every answer once.

The four lines look like one program. Read like that, line 2 uses `a` after it was moved. Replacement: "`a` is a `String`. Each line stands on its own. Connect it to what it does."

"Use every answer once" can go, because there are four of each.

- `which-are-copy`: see 5.
- `read-the-error`: see 3.
- `what-is-copied`, `function-keeps-it`, `why-return-it`: no findings.

---

## `cloakroom`

### 14. "A cloakroom is ownership in real life": **unclear**

> A cloakroom is ownership in real life. Once you hand in your coat, you no longer have it. Once you get it back, the cloakroom no longer has it.

In real life the coat stays yours. You only let the cloakroom keep it for a while. That is close to the opposite of a move, and the next module is about lending. A learner who thinks it through gets the wrong picture of the word this module is about.

Replacement: "In a cloakroom, a coat is only ever in one place. Once you hand it in, you no longer have it. Once you get it back, the cloakroom no longer has it. Here we go one step further: while a coat hangs in the room, the room owns it."

### 15. Steps `inventory` and `hand-back`: the hints miss the likely mistake: **unclear**

> To return two values, put them in round brackets: `(room, list)`.
> Hint 2: A `Vec` has `.clone()` too. It clones every item in the list.

With this, the obvious line is `(room, room.clone())`. It does not compile, because the room has already moved into the first place. The compiler then suggests `(room.clone(), room.clone())`. That compiles and breaks the rule, because the originals are gone. In `hand_back` the same happens with `(room, room.remove(number))`. The suggested `(room.clone(), room.remove(number))` compiles, and the coat is still in the room.

Confirmed: all four versions compiled, and the two that build were run. The kept room had a new address, and `hand_back` returned `(["red", "black"], "black")`.

Add to `inventory` as hint 3: "Make the copy first, in a line of its own: `let list = room.clone();`. In `(room, room.clone())`, the room has already moved when you want to copy it." The hint for `hand-back` already shows a line of its own.

### 16. *Milestone*, `///` and `::{ }`: **nitpick**

> /// Milestone 1: hang a coat at the end of the room, and return the room.
> use cloakroom::{hand_back, hand_in, inventory};

The page calls them steps, the file calls them milestones. Use one word. The learner knows `//` but not `///`, and `use exercise::double;` but not several names in curly brackets. Use `//` in the file, and add to the paragraph about `main.rs`: "The curly brackets in its first line fetch three functions at once."

### 17. The rule about originals: **nitpick** (repetition)

"The coats in the room have to be the originals" is said for all three functions. Then `hand-in` says it twice more and `hand-back` twice more. Once at the top is enough, plus one word about the coat itself: "The coats have to be the originals, those in the room and the one you hand back."

Otherwise it is clear what counts as right for every input: an empty room, equal coats, and coats with empty text. My solution compiled and ran with the given `main.rs`. The unfinished project stops with "not yet implemented", as the text says.
