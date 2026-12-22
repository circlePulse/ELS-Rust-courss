# Answer sheet: Rust

This sheet is for testing the app. It gives away every answer, so put it aside when you want to learn.

To try a code answer, select everything in the editor, paste the answer over it, and press **Check my answer**. A line in the sheet such as “2 of 4 tests fail” should match what you see. If the app disagrees with this sheet, the app is wrong, and that is worth reporting.

The file is written by `npm run answers`, which ran every code answer below through the app's own checks and noted what came back.

## Ownership

### 1. Just enough Rust to start

*Lesson*

**Where is the text `hi` itself kept?**

- Correct: On the heap. *The heap holds the text. The stack only holds a pointer to it, its length and its capacity.*
- Wrong: On the stack, inside `word`. *`word` has a fixed size, so it cannot hold a text that may grow. It holds a pointer to the text.*
- Wrong: In both places. *There is only one copy of the text. The stack part just says where to find it.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 2. Every value has one owner

*Lesson*

**After `let b = a;`, who frees the text?**

- Correct: `b`, when it goes out of scope. *`b` is the owner now, so its scope decides.*
- Wrong: `a`, because it created the text. *Who created it does not matter. Ownership moved to `b`.*
- Wrong: Both, one after the other. *That would free the same memory twice, which is exactly what the rule prevents.*
- Wrong: Nobody, until the program ends. *The text is freed as soon as its owner goes out of scope, even if the program runs on.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 3. Follow a String through memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
hi there, 3
```

### 4. Can you still use it?

*Predict*

**What happens when you try to run this?**

- Correct: It does not compile. *`greet(user)` moves the text into `greet`. After that line `user` owns nothing, so the compiler refuses the last line.*
- Wrong: It prints both lines. *It would in a language where both names refer to the same object. Here, `user` gave its value away.*
- Wrong: It prints the first line, then crashes. *Rust finds this mistake while compiling, so the program never starts.*
- Wrong: It prints both lines, but the second name is empty. *A moved variable is not empty. It cannot be used at all.*

A wrong guess still finishes the unit. In both cases the app then runs the program and shows the compiler's error, E0382.

### 5. When you do get a copy

*Lesson*

**After which of these can you still use `x`?**

- Correct: `let x = 7; let y = x;`. *A whole number is `Copy`, so `x` keeps its value.*
- Correct: `let x = true; let y = x;`. *`bool` is `Copy` too.*
- Correct: `let x = String::from("a"); let y = x.clone();`. *`y` gets its own text, and `x` keeps the original.*
- Wrong: `let x = String::from("a"); let y = x;`. *A `String` moves. `y` is the owner now.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 6. Copy or move?

*Predict*

**What happens when you try to run this?**

- Correct: It prints `Total: 20 becomes 40`. *`price` is a number, so `double` gets a copy. `label` does move, but nobody uses it afterwards.*
- Wrong: It does not compile, because `price` was given to `double`. *Numbers are `Copy`. `double` gets its own copy, and `price` stays usable.*
- Wrong: It does not compile, because `label` was given to `title`. *It was, but moving is not a mistake. Only *using* `label` after the move would be, and nothing does.*

A wrong guess still finishes the unit. In both cases the app then runs the program and shows its output:

```text
Total: 20 becomes 40
```

### 7. Fix a use after a move

*Exercise*

If you change nothing: it does not compile, with error E0382.

#### Correct: Give away a copy

```rs
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
```

The app should accept it: all 4 tests pass.

#### Correct: Let banner borrow the name

```rs
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: &str) -> String {
    format!("*** {name} ***")
}
```

The app should accept it: all 4 tests pass.

#### Correct: Use the name first, then give it away

```rs
pub fn receipt(customer: String) -> String {
    let bottom = format!("Paid by {customer}");
    let top = banner(customer);
    format!("{top}\n{bottom}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
```

The app should accept it: all 4 tests pass.

#### Correct: Have banner give the name back

```rs
pub fn receipt(customer: String) -> String {
    let (top, customer) = banner(customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> (String, String) {
    (format!("*** {name} ***"), name)
}
```

The app should accept it: all 4 tests pass.

#### Wrong: The answer for Ada, written out by hand

```rs
pub fn receipt(_customer: String) -> String {
    String::from("*** Ada ***\nPaid by Ada")
}
```

The app should reject it: 3 of 4 tests fail: “Keeps spaces and accents”, “Works for an empty name”, “Works for another name”.

Why it is wrong: It is only right for one name. The tests also use names that the task does not show.

#### Wrong: Dropping the name from the second line

```rs
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
```

The app should reject it: 4 of 4 tests fail: “Keeps spaces and accents”, “Works for an empty name”, “Works for another name”, “Works for the example”.

Why it is wrong: It compiles, because the name is no longer needed after the move. But the receipt does not say who paid.

#### Wrong: Adding & to the call only

```rs
pub fn receipt(customer: String) -> String {
    let top = banner(&customer);
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The call now lends the name, but `banner` still asks for a `String` of its own. Both sides have to agree.

#### Question after finishing

**Suppose you fix this with `banner(customer.clone())`. What does the clone cost?**

- Correct: A new block of heap memory with a second copy of the name. *`clone` on a `String` asks for memory and copies the whole text. For a short name that hardly matters.*
- Wrong: Nothing, because only the pointer is copied. *That describes a move. A clone copies the text itself.*
- Wrong: The original name, which can no longer be used. *The original stays exactly as it was. That is the point of a clone.*

### 8. Into a function and back

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
hey!
```

### 9. Take it, change it, give it back

*Exercise*

If you change nothing: 4 of 4 tests fail: “Adds the name on a new line”, “Hands back the same letter”, “Keeps every line of the letter”, “Works for an empty letter”.

#### Correct: Move it into a mut variable

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}
```

The app should accept it: all 4 tests pass.

#### Correct: Mark the parameter as mut

```rs
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter
}
```

The app should accept it: all 4 tests pass.

#### Correct: Use +

```rs
pub fn sign(letter: String, name: String) -> String {
    letter + "\n" + &name
}
```

The app should accept it: all 4 tests pass.

#### Wrong: Building a new text with format!

```rs
pub fn sign(letter: String, name: String) -> String {
    format!("{letter}\n{name}")
}
```

The app should reject it: 1 of 4 tests fails: “Hands back the same letter”.

Why it is wrong: The words are right, but this copies the whole letter into new memory and throws the original away. The task asks for the same letter back.

#### Wrong: Changing a clone

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}
```

The app should reject it: 1 of 4 tests fails: “Hands back the same letter”.

Why it is wrong: It signs a copy, and the letter it was given is thrown away.

#### Wrong: Forgetting the new line

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str(&name);
    signed
}
```

The app should reject it: 3 of 4 tests fail: “Adds the name on a new line”, “Keeps every line of the letter”, “Works for an empty letter”.

Why it is wrong: The name ends up on the same line as the letter.

#### Wrong: A semicolon after the last line

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed;
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: With a semicolon, the last line is no longer the value of the function, so it returns nothing.

#### Wrong: Forgetting mut

```rs
pub fn sign(letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}
```

The app should reject it: it does not compile, with error E0596.

Why it is wrong: Variables cannot be changed unless they are marked `mut`.

### 10. When the owner goes out of scope

*Lesson*

**What does `drop(x)` do when `x` is a `String`?**

- Correct: It takes ownership of `x`, which is then freed when `drop` ends. *It is an ordinary move into a function that does not give anything back.*
- Wrong: It marks `x`, so that it is freed when the program has time. *There is no later. The text is freed before the next line runs.*
- Wrong: It empties `x`, so that you can fill it again. *Afterwards, `x` has been moved. Reading it is error E0382.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 11. Who is freed first?

*Predict*

**In which order are the three values freed?**

- Correct: b, then c, then a. *`b` moved into `keep`, so it is freed when `keep` ends. The variables of `main` follow at the end, the newest first.*
- Wrong: a, then b, then c. *`b` does not wait for the others, because `main` no longer owns it. And the variables of a function are freed newest first.*
- Wrong: c, then b, then a. *That would be right if `b` still belonged to `main`. But it moved into `keep`.*
- Wrong: b, then a, then c. *`b` does come first. The other two are freed in reverse order, so `c` goes before `a`.*

A wrong guess still finishes the unit. In both cases the app then runs the program and shows its output:

```text
keeping b
freeing b
still here: a and c
freeing c
freeing a
```

### 12. Cause the error on purpose

*Exercise*

If you change nothing: “Expected: it did not compile. What happened: it ran”.

#### Correct: Print the variable that was moved

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {ticket}");
}
```

The app should accept it: “Correct”.

#### Correct: Move it a second time

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    let second = ticket;
    println!("{holder} {second}");
}
```

The app should accept it: “Correct”.

#### Correct: Free it first

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    drop(holder);
    println!("{holder}");
}
```

The app should accept it: “Correct”.

#### Wrong: Printing holder twice

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {holder}");
}
```

The app should reject it: “Expected: it did not compile. What happened: it ran”.

Why it is wrong: `holder` is the owner, so it can be used as often as you like. The program still compiles.

#### Wrong: A misspelled name

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {tiket}");
}
```

The app should reject it: “Expected error E0382, but the compiler reported E0425”.

Why it is wrong: It fails, but for a different reason: Rust does not know the name `tiket`. That is error E0425.

#### Wrong: The right error plus another one

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    holder.push('!');
    println!("{holder} {ticket}");
}
```

The app should reject it: “E0382 is there, but so is another error: E0596”.

Why it is wrong: E0382 is there, but the task asks for no other error. Changing a variable without `mut` adds E0596.

### 13. Check what you know about ownership

*Quiz*

The pass mark is 5 of 6. Get more than 1 wrong and the unit should stay unfinished and offer another round.

1. **`a` is a `String`. What does `let b = a;` copy?**
   
   - Correct: Only the pointer, the length and the capacity. *The three small values on the stack go to `b`. The text on the heap is not touched.*
   - Wrong: The text on the heap. *That is what `clone` does.*
   - Wrong: Everything, on the stack and on the heap. *A move never copies the heap data, however large it is.*

2. **`a` is a `String`. Connect each line to what it does.**
   
   - `let b = a;` goes to: Gives the text a new owner
   - `let b = a.clone();` goes to: Makes a second text
   - `drop(a);` goes to: Frees the text now
   - `println!("{a}");` goes to: Only reads the text
   
   Why: Only the first and third line take `a` away from you. After the other two, `a` is still the owner.

3. **`main` passes a `String` to a function that returns nothing. When is the text freed?**
   
   - Correct: When that function ends. *The parameter became the owner, and it goes out of scope there.*
   - Wrong: When `main` ends. *`main` gave the text away, so its scope no longer matters.*
   - Wrong: Only if the function calls `drop`. *That is not needed. Every owner frees its value when it goes out of scope.*

4. **Which of these types are copied by `let y = x;`, so that `x` stays usable?**
   
   - Correct: `i32`, a whole number. *Numbers are `Copy`.*
   - Correct: `bool`, true or false. *`bool` is `Copy`.*
   - Wrong: `String`, a text that can grow. *It owns heap memory, so it moves.*
   - Wrong: `Vec<i32>`, a list of whole numbers. *The list keeps its items on the heap, so it moves, even though each number in it is `Copy`.*

5. **This function compiles. Why does it return `text` as well?**
   
   ```rust
   fn measure(text: String) -> (String, usize) {
       let length = text.len();
       (text, length)
   }
   ```
   
   - Correct: So that the caller gets the text back. *Calling `measure` moves the text in. Returning it moves it out again.*
   - Wrong: Because the text would never be freed otherwise. *It would be. The text would be freed when `measure` ends, and the caller could not use it any more.*
   - Wrong: Because a function has to return everything it takes. *There is no such rule. Most functions do not.*

6. **The compiler says `borrow of moved value: token`. What do you look for first?**
   
   - Correct: An earlier line that gave `token` away. *The compiler marks it with “value moved here”. That line, or the one that uses `token` afterwards, has to change.*
   - Wrong: A place where `token` was never given a value. *That is a different error, about a variable that may not have been set.*
   - Wrong: A missing `mut`. *`mut` is about changing a value, not about who owns it.*

### 14. Run a cloakroom

*Project*

Press **Start project** first. If you change nothing and check milestone 1: 5 of 5 tests fail: “A new coat goes to the end”, “An empty room gets its first coat”, “The coat itself is in the room”, “The other coats are not copied”, “Two equal coats are both kept”.

#### Correct, all milestones: Step by step

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.remove(number);
    (room, coat)
}
```

Check milestone 3 and the app should accept it: all 14 tests pass.

#### Correct, all milestones: With mut parameters

```rs
pub fn hand_in(mut room: Vec<String>, coat: String) -> Vec<String> {
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(mut room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room.remove(number);
    (room, coat)
}
```

Check milestone 3 and the app should accept it: all 14 tests pass.

#### Wrong, milestone 1: Copying the whole room

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room.clone();
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    todo!()
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
```

Check milestone 1 and the app should reject it: 1 of 5 tests fails: “The other coats are not copied”.

Why it is wrong: The new coat is the real one, but every other coat has been replaced by a copy.

#### Wrong, milestone 1: Hanging up a copy

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat.clone());
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    todo!()
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
```

Check milestone 1 and the app should reject it: 1 of 5 tests fails: “The coat itself is in the room”.

Why it is wrong: The room gets a second coat that looks the same, and the real one is thrown away.

#### Wrong, milestone 1: Putting the coat at the front

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.insert(0, coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    todo!()
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
```

Check milestone 1 and the app should reject it: 3 of 5 tests fail: “A new coat goes to the end”, “The coat itself is in the room”, “The other coats are not copied”.

Why it is wrong: The task says at the end, and the order decides which number a coat has.

#### Wrong, milestone 2: Mixing up the original and the copy

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (list, room)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
```

Check milestone 2 and the app should reject it: 1 of 8 tests fails: “The room keeps the original coats”.

Why it is wrong: The office gets the real coats, and the room is left with copies. The two lists look equal, so you only notice if you ask which is which.

#### Wrong, milestone 2: Returning the same list twice

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    (room, room)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
```

Check milestone 2 and the app should reject it: it does not compile, with error E0382.

Why it is wrong: The first `room` in the brackets is a move, so there is nothing left for the second.

#### Wrong, milestone 2: Giving the office an empty list

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = Vec::new();
    (room, list)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    todo!()
}
```

Check milestone 2 and the app should reject it: 1 of 8 tests fails: “Both lists name every coat”.

Why it is wrong: It compiles, but the office list does not name any coats.

#### Wrong, milestone 3: Pointing at the coat in the list

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number];
    (room, coat)
}
```

Check milestone 3 and the app should reject it: it does not compile, with error E0507.

Why it is wrong: `room[number]` only points at the coat, which still belongs to the list. Rust does not let you leave a hole in the list like that.

#### Wrong, milestone 3: Handing back a copy

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let coat = room[number].clone();
    (room, coat)
}
```

Check milestone 3 and the app should reject it: 5 of 14 tests fail: “It is the coat itself”, “The coat is no longer in the room”, “The last coat leaves an empty room”, “The other coats are not copied”, “The others keep their order”.

Why it is wrong: The customer leaves with a copy, and the real coat is still in the room.

#### Wrong, milestone 3: Using swap_remove

```rs
pub fn hand_in(room: Vec<String>, coat: String) -> Vec<String> {
    let mut room = room;
    room.push(coat);
    room
}

pub fn inventory(room: Vec<String>) -> (Vec<String>, Vec<String>) {
    let list = room.clone();
    (room, list)
}

pub fn hand_back(room: Vec<String>, number: usize) -> (Vec<String>, String) {
    let mut room = room;
    let coat = room.swap_remove(number);
    (room, coat)
}
```

Check milestone 3 and the app should reject it: 2 of 14 tests fail: “The other coats are not copied”, “The others keep their order”.

Why it is wrong: `swap_remove` fills the gap with the last coat. It is faster, but it changes the order.

#### Running the finished program

With a correct answer in place, **Run** should show:

```text
In the room: ["red scarf", "black coat", "grey hat"]
Handed back: black coat
Still in the room: ["red scarf", "grey hat"]
The office list still says: ["red scarf", "black coat", "grey hat"]
```
