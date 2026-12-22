# Answer sheet: Rust

This sheet is for testing the app. It gives away every answer, so put it aside when you want to learn.

To try a code answer, select everything in the editor, paste the answer over it, and press **Check my answer**. A line in the sheet such as “2 of 4 tests fail” should match what you see. If the app disagrees with this sheet, the app is wrong, and that is worth reporting.

The file is written by `npm run answers`, which ran every code answer below through the app's own checks and noted what came back.

## Toolchain and Cargo

### 1. Install Rust

*Lesson*

**You read that a new version of Rust is out. Which tool gets it for you?**

- Correct: `rustup`. *`rustup` manages Rust itself. The command is `rustup update`.*
- Wrong: `cargo`. *Cargo looks after your projects and the libraries they use, not after Rust itself.*
- Wrong: `rustc`. *`rustc` is the compiler. It is one of the things that gets updated.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 2. Your first program

*Lesson*

**What does this print?**

```rust
let a = 3;
println!("{a} + {a} = {}", a + a);
```

- Correct: `3 + 3 = 6`. *`{a}` is replaced by the value of `a`. The empty brackets get what comes after the text, which is `a + a`.*
- Wrong: `6 = 6`. *The `+` stands inside the text, between two pairs of brackets, so it is printed as it is.*
- Wrong: `{a} + {a} = 6`. *`println!` fills in every name between curly brackets, not only the empty ones.*
- Wrong: `3 + 3 = {}`. *The empty brackets are filled with the value after the text.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 3. Checked before it runs

*Lesson*

**A program prints `Start` in line 2. Line 900 uses a name that does not exist. What do you see when you try to run it?**

- Correct: Only a message from the compiler. *The whole program is checked first. One mistake anywhere means that there is no program to run.*
- Wrong: `Start`, and then an error. *That would need the program to start before line 900 has been checked. Rust checks everything first.*
- Wrong: `Start`, and line 900 is skipped. *Rust never skips a line that it does not understand.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 4. A project of your own

*Lesson*

**You changed twenty lines and only want to know whether they compile. Which command is made for that?**

- Correct: `cargo check`. *It does all the checking and leaves out the slow part, which is producing the program.*
- Wrong: `cargo build`. *This tells you too, but it also produces a program that you do not need yet.*
- Wrong: `cargo build --release`. *This is the slowest one, because it also makes the program fast.*
- Wrong: `cargo new`. *This makes a new project.*

**You delete the folder `target`. What have you lost?**

- Correct: Nothing that you wrote. *`target` only holds what Cargo produced. The next `cargo run` makes it again and takes a little longer.*
- Wrong: Your code. *Your code is in `src`.*
- Wrong: The list of libraries that the project needs. *That list is in `Cargo.toml`.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 5. Read a compiler error

*Lesson*

**Which line do you change?**

```
error: expected `;`, found `println`
 --> src/main.rs:2:24
  |
2 |     let crab = "Ferris"
  |                        ^ help: add `;` here
3 |     println!("Hello, {crab}!");
  |     ------- unexpected token
```

- Correct: Line 2. *The semicolon is missing at the end of line 2. The compiler noticed it when line 3 began.*
- Wrong: Line 3. *Nothing is wrong with line 3. It is only the place where the compiler could no longer make sense of the code.*

**What does this program need?**

```
error[E0423]: cannot find function `println` in this scope
 --> src/main.rs:3:5
  |
3 |     println("Hello, {crab}!");
  |     ^^^^^^^ not found in this scope
  |
  = note: a macro named `println` exists in another namespace
help: use `!` to invoke the macro
  |
3 |     println!("Hello, {crab}!");
  |            +
```

- Correct: A `!` after `println` in line 3. *`println!` is a macro. Without the `!`, Rust looks for a function with that name and does not find one.*
- Wrong: A function called `println`, written by you. *That would make the message go away, but Rust already has what you need. The `help` shows how to write it.*
- Wrong: A variable called `crab`. *The marks are under `println`, not under `crab`.*

**This one is harder. Here is a program, and the first message that it causes.**

```rust
fn main() {
    println!("Low tide at six);
    println!("High tide at noon");
}
```

```
error: prefix `noon` is unknown
 --> src/main.rs:3:28
  |
3 |     println!("High tide at noon");
  |                            ^^^^ unknown prefix
```

Where is the mistake?

- Correct: In line 2. *The closing quote is missing after `six`. So the text ran on to the next quote, in line 3, and from there on the compiler took text for code and code for text.*
- Wrong: In line 3, at the word `noon`. *Line 3 is fine by itself. The compiler got confused before that. Look at the quotes in the line above.*
- Wrong: In line 4. *The last bracket is right. Look for a quote that is missing.*

A wrong answer is marked and explained. The unit is finished once every question has an answer, right or wrong.

### 6. Fix what the compiler found

*Exercise*

If you change nothing: “Expected: it ran. What happened: it did not compile (“expected `;`, found keyword `let`”, “cannot find macro `printn` in this scope”, E0425)”.

#### Correct: Repair the three places

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}
```

The app should accept it: “Correct”.

#### Correct: Use print! and start the new line yourself

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.\n");
    println!("It leaves from {harbour}.");
}
```

The app should accept it: “Correct”.

#### Correct: Rename the variable

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbor = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}
```

The app should accept it: “Correct”.

#### Wrong: Taking the second suggestion

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    print!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbour}.");
}
```

The app should reject it: “Expected it to print "The Alma sails with a crew of 4.\nIt leaves from Vlissingen.", but it printed "The Alma sails with a crew of 4.It leaves from Vlissingen."”.

Why it is wrong: The compiler suggests `print!`, because that name is closest. `print!` exists, but it does not start a new line afterwards, so both sentences end up on one line. A suggestion is only a guess.

#### Wrong: Removing the line with the unknown name

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    println!("The {boat} sails with a crew of {crew}.");
}
```

The app should reject it: “Expected it to print "The Alma sails with a crew of 4.\nIt leaves from Vlissingen.", but it printed "The Alma sails with a crew of 4."”.

Why it is wrong: It compiles, but the program no longer says where the boat leaves from.

#### Wrong: Repairing two of the three

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    let harbour = "Vlissingen";
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {harbor}.");
}
```

The app should reject it: “Expected: it ran. What happened: it did not compile (E0425)”.

Why it is wrong: The name `harbor` is still unknown. As long as one mistake is left, there is no program.

#### Wrong: Printing the brackets

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {{harbour}}.");
}
```

The app should reject it: “Expected it to print "The Alma sails with a crew of 4.\nIt leaves from Vlissingen.", but it printed "The Alma sails with a crew of 4.\nIt leaves from {harbour}."”.

Why it is wrong: With doubled brackets, `println!` prints a bracket instead of filling in the variable.

### 7. Break it on purpose

*Exercise*

If you change nothing: “Expected: it did not compile. What happened: it ran”.

#### Correct: Misspell a name

```rs
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tied}.");
    println!("The water is {depth} metres deep.");
}
```

The app should accept it: “Correct”.

#### Correct: Remove the line that creates the variable

```rs
fn main() {
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should accept it: “Correct”.

#### Correct: Use it before it is created

```rs
fn main() {
    println!("The tide is {tide}.");
    let tide = "high";
    let depth = 7;
    println!("The water is {depth} metres deep.");
}
```

The app should accept it: “Correct”.

#### Correct: Call a function that does not exist

```rs
fn main() {
    let tide = "high";
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
    sail();
}
```

The app should accept it: “Correct”.

#### Wrong: Changing only the text

```rs
fn main() {
    let tide = "low";
    let depth = 2;
    println!("The tied is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should reject it: “Expected: it did not compile. What happened: it ran”.

Why it is wrong: The words inside the quotes are up to you, so the program still compiles.

#### Wrong: Removing a semicolon

```rs
fn main() {
    let tide = "high"
    let depth = 7;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should reject it: “Expected error E0425, but the compiler reported “expected `;`, found keyword `let`””.

Why it is wrong: This does not compile either, but for another reason: the code is not finished. This error has no code.

#### Wrong: Removing the ! from println!

```rs
fn main() {
    let tide = "high";
    let depth = 7;
    println("The tide is high.");
    println!("The water is {depth} metres deep. It is {tide}.");
}
```

The app should reject it: “Expected error E0425, but the compiler reported E0423”.

Why it is wrong: Here Rust knows the name, but only as a macro. That is error E0423.

#### Wrong: The right error plus another one

```rs
fn main() {
    let depth = 7;
    println("The tide is high.");
    println!("The water is {dept} metres deep, not {depth}.");
}
```

The app should reject it: “E0425 is there, but so is another error: E0423”.

Why it is wrong: E0425 is there, but the task asks for no other error. The missing `!` adds E0423.

#### Wrong: Creating a variable that nobody uses

```rs
fn main() {
    let tide = "high";
    let depth = 7;
    let spare = 1;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should reject it: “Expected: it did not compile. What happened: it ran”.

Why it is wrong: That is only a warning. The program is still made, and it runs.

### 8. Errors and their causes

*Quiz*

The pass mark is 5 of 6. Get more than 1 wrong and the unit should stay unfinished and offer another round.

1. **Connect each message to its cause.**
   
   - cannot find value `dept` in this scope goes to: A name is misspelled, or was never created
   - expected `;`, found `println` goes to: The line above is not finished
   - unterminated double quote string goes to: A text has a beginning and no end
   - warning: unused variable: `spare` goes to: Nothing is broken, but a value is never used
   
   Why: The first line of a message usually tells you which kind of mistake to look for.

2. **Connect each command to what it does.**
   
   - `cargo new tide` goes to: Makes a folder with a small program in it
   - `cargo check` goes to: Says whether the code compiles, and stops there
   - `cargo run` goes to: Compiles if needed, then starts the program
   - `cargo build --release` goes to: Makes a fast program, but does not start it
   
   Why: While you work, `cargo check` and `cargo run` are the two you need most.

3. **You change one line, and suddenly the compiler reports eleven errors. What do you do first?**
   
   - Correct: Fix the first one and compile again. *One mistake often causes several messages. After the first fix, many of the others may be gone.*
   - Wrong: Fix the last one, because it is closest on the screen. *Later messages are often only consequences of an earlier mistake.*
   - Wrong: Read all eleven before you change anything. *Sometimes useful, but usually a waste of time, because many of them may have the same cause.*

4. **The compiler adds a line that starts with `help`. What is it?**
   
   - Correct: A guess at what you meant, which is often right. *The compiler knows the rules of Rust, but not your intention. Read the suggestion before you use it.*
   - Wrong: The correct solution. *It usually makes the code compile. Whether the program then does what you want is another matter.*
   - Wrong: A second error that you also have to fix. *It belongs to the error above it.*

5. **Your program has one mistake, in its last line, and it is an error. Which lines of its output do you see?**
   
   - Correct: None. *An error means that no program is made. That is true wherever the mistake is.*
   - Wrong: All except the last. *The compiler checks the whole program before any of it runs.*
   - Wrong: All of them. *That is what happens with a warning. After an error there is no program to run.*

6. **Where does a Cargo project keep the code that you write?**
   
   - Correct: `src`. *The program starts in `src/main.rs`.*
   - Wrong: `target`. *That is where Cargo puts what it makes.*
   - Wrong: `Cargo.toml`. *This file describes the project. It holds no Rust code.*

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
