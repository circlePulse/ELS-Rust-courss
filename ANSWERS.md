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

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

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

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. Checked before it runs

*Lesson*

**A program prints `Start` in line 2. Line 900 uses a name that does not exist. What do you see when you try to run it?**

- Correct: Only a message from the compiler. *The whole program is checked first. One mistake anywhere means that there is no program to run.*
- Wrong: `Start`, and then an error. *That would need the program to start before line 900 has been checked. Rust checks everything first.*
- Wrong: `Start`, and line 900 is skipped. *Rust never skips a line that it does not understand.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. A project of your own

*Lesson*

**You changed twenty lines and only want to know whether they compile. Which command is made for that?**

- Correct: `cargo check`. *It does nearly all the checking and leaves out the slow part, which is producing the program.*
- Wrong: `cargo build`. *This tells you too, but it also produces a program that you do not need yet.*
- Wrong: `cargo build --release`. *This is the slowest one, because it also makes the program fast.*
- Wrong: `cargo new`. *This makes a new project.*

**You delete the folder `target`. What have you lost?**

- Correct: Nothing that you wrote. *`target` only holds what Cargo produced. The next `cargo run` makes it again and takes a little longer.*
- Wrong: Your code. *Your code is in `src`.*
- Wrong: The list of libraries that the project needs. *That list is in `Cargo.toml`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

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

**What did the author of this program forget?**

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

**This one is harder. Here is a program, and the start of the first message that it causes.**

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

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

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

Why it is wrong: The compiler suggests `print!`, which is one letter away. `println!` is just as close. `print!` exists, but it does not start a new line afterwards, so both sentences end up on one line. A suggestion is only a guess.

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

Why it is wrong: The words outside the curly brackets are up to you, so the program still compiles.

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

#### Wrong: Misspelling println!

```rs
fn main() {
    let tide = "high";
    let depth = 7;
    printn!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should reject it: “Expected error E0425, but the compiler reported “cannot find macro `printn` in this scope””.

Why it is wrong: `println!` is a macro. A macro that Rust does not know is an error without a code. The task asks for a variable or a function.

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

The pass mark is 5 of 6. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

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

5. **The compiler reports one error in your program, in the last line. Which lines of the program's output do you see?**
   
   - Correct: None. *An error means that no program is made. That is true wherever the mistake is.*
   - Wrong: All except the last. *The compiler checks the whole program before any of it runs.*
   - Wrong: All of them. *That is what happens with a warning. After an error there is no program to run.*

6. **Where does a Cargo project keep the code that you write?**
   
   - Correct: `src`. *The program starts in `src/main.rs`.*
   - Wrong: `target`. *That is where Cargo puts what it makes.*
   - Wrong: `Cargo.toml`. *This file describes the project. It holds no Rust code.*

## Rust syntax, fast

### 1. Variables that stay put

*Lesson*

**Which of these compile and print `6`? There can be more than one.**

- Correct: `let mut n = 5; n = 6; println!("{n}");`. *`mut` allows the variable to change.*
- Correct: `let n = 5; let n = 6; println!("{n}");`. *The second `let` creates a new variable with the same name. The first one has not changed, but its name now means something else.*
- Wrong: `let n = 5; n = 6; println!("{n}");`. *Without `mut`, the second statement is an error.*
- Wrong: `let n = 5; { let n = 6; } println!("{n}");`. *The inner `n` only exists inside the block. After it, the name means the outer `n` again, which is still 5.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Same name, twice

*Predict*

**What does it print?**

- Correct: `inside: 20`, then `outside: 2`. *The third `boats` is made from the second one and only exists inside the block. After the block, the name means the second one again.*
- Wrong: `inside: 20`, then `outside: 20`. *That would be right if line 5 changed the variable. But it starts with `let`, so it creates a new one, which is gone after the block.*
- Wrong: `inside: 10`, then `outside: 1`. *Line 3 already created a second `boats` with the value 2. From there on, the name means that one.*
- Wrong: Nothing, because it does not compile. *Without `mut` you cannot change a variable, but nothing is changed here. Each `let` makes a new one.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
inside: 20
outside: 2
```

### 3. Numbers have sizes

*Lesson*

**`n` is an `i32` with the value 5. Which one gives `2.5`?**

- Correct: `n as f64 / 2.0`. *`n` is converted first, and then two numbers of type `f64` are divided.*
- Wrong: `n / 2`. *Both are whole numbers, so the result is one too: 2.*
- Wrong: `(n / 2) as f64`. *The division comes first and gives 2. Converting 2 does not bring back what was dropped.*
- Wrong: `n / 2.0`. *An `i32` and an `f64` do not mix, so this does not compile.*

**You count the visitors of a website. This year there may be several billion. Which whole-number type has room for that?**

- Correct: `u64`. *It cannot be negative, and with 64 bits it reaches far beyond what you will ever need.*
- Wrong: `i32`. *It ends at about 2.1 billion.*
- Wrong: `u8`. *It ends at 255.*
- Wrong: `f64`. *It would be large enough, but it is not a whole-number type. A whole number says what you mean, and it is always exact.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. Make the numbers fit

*Exercise*

If you change nothing: “Expected: it ran. What happened: it did not compile (E0308, E0277)”.

#### Correct: Convert where a count meets a price

```rs
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}
```

The app should accept it: “Correct”.

#### Correct: Keep the u8 and convert it

```rs
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children as i32;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}
```

The app should accept it: “Correct”.

#### Correct: Make every number an f64

```rs
fn main() {
    let adults = 2.0;
    let children = 3.0;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}
```

The app should accept it: “Correct”.

#### Wrong: Converting the prices to whole numbers

```rs
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults * adult_price as i32 + children * child_price as i32;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}
```

The app should reject it: “Expected it to print "5 people pay 43.75\nThat is 8.75 each", but it printed "5 people pay 42\nThat is 8 each"”.

Why it is wrong: Now everything is a whole number and it compiles, but `as i32` cuts 12.5 down to 12 and 6.25 down to 6. The family pays too little.

#### Wrong: Converting only at the end

```rs
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", (total as i32 / people) as f64);
}
```

The app should reject it: “Expected it to print "5 people pay 43.75\nThat is 8.75 each", but it printed "5 people pay 43.75\nThat is 8 each"”.

Why it is wrong: The total is right, but the division happens between whole numbers. The part after the point is gone before `as f64` can save it.

#### Wrong: Removing only the u8

```rs
fn main() {
    let adults = 2;
    let children = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children;
    let total = adults * adult_price + children * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people);
}
```

The app should reject it: “Expected: it ran. What happened: it did not compile (E0277)”.

Why it is wrong: Now the sum is an `i32`, as `people` asks. Whole numbers and prices still do not mix.

#### Wrong: Forgetting that children is a u8

```rs
fn main() {
    let adults = 2;
    let children: u8 = 3;
    let adult_price = 12.5;
    let child_price = 6.25;

    let people: i32 = adults + children;
    let total = adults as f64 * adult_price + children as f64 * child_price;
    println!("{people} people pay {total}");
    println!("That is {} each", total / people as f64);
}
```

The app should reject it: “Expected: it ran. What happened: it did not compile (E0308)”.

Why it is wrong: The multiplications are repaired. But the sum of two `u8` numbers is a `u8` too, and `people` asks for an `i32`.

### 5. Functions and if

*Lesson*

**What does `fee(10)` give back?**

```rust
fn fee(days: i32) -> i32 {
    if days > 10 {
        return 0;
    }
    if days > 5 {
        return 20;
    }
    50
}
```

- Correct: `20`. *10 is not greater than 10, so the first `if` is skipped. It is greater than 5, so the second one returns 20.*
- Wrong: `0`. *`>` means greater than. For 10 and above you would write `>=`.*
- Wrong: `50`. *This line is only reached if no `return` came before it.*
- Wrong: `20`, and then `50`. *`return` ends the function, so it gives back one value.*

**A function takes a depth in metres and gives back whether it is safe. Which first line is correct?**

- Correct: `fn is_safe(depth: f64) -> bool`. *The parameter has a type, and the result is `true` or `false`.*
- Wrong: `fn is_safe(depth) -> bool`. *A parameter always needs a type.*
- Wrong: `fn is_safe(depth: f64)`. *Without `->`, the function gives back nothing.*
- Wrong: `fn is_safe(f64 depth) -> bool`. *In Rust, the name comes first, then a colon, then the type.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. One more than the largest

*Predict*

**What happens when you run this with a debug build, as this app does?**

- Correct: It prints `255`, then it crashes. *The second call needs 256, which a `u8` cannot hold. A debug build checks every sum and stops the program rather than going on with a wrong number.*
- Wrong: It prints `255`, then `256`. *256 does not fit into one byte. The type of a value never changes to make room.*
- Wrong: It prints `255`, then `0`. *That is what a release build does. A debug build checks for this.*
- Wrong: It does not compile. *Inside `one_more`, the compiler only knows that `n` is some `u8`. Most of them are fine.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the crash.

### 7. Almost everything has a value

*Lesson*

**What is the value of `n`?**

```rust
let n = {
    let a = 2;
    let b = a + 3;
    b * 2
};
```

- Correct: `10`. *The last line has no semicolon, so its value is the value of the block. `b` is 5, and twice that is 10.*
- Wrong: `5`. *This is the value of `b`. The line after it is the last one.*
- Wrong: `()`. *That would be right if there was a semicolon after `b * 2`. The one after the closing bracket belongs to `let n = ...`.*

**`x` is an `i32`. Which of these compiles?**

- Correct: `let sign = if x < 0 { -1 } else { 1 };`. *Both sides are whole numbers, and every case is covered.*
- Wrong: `let sign = if x < 0 { -1 };`. *What would `sign` be if `x` is 5? The `else` is missing.*
- Wrong: `let sign = if x < 0 { -1 } else { "plus" };`. *A number on one side and a text on the other. `sign` can only have one type.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. How your answers are checked

*Lesson*

**A test fails with this message. What happened?**

```
assertion `left == right` failed: larger(4, 9)
  left: 4
 right: 9
```

- Correct: `larger(4, 9)` gave back 4, but 9 was expected. *`left` is the result of your function, and `right` is what the test wanted.*
- Wrong: `larger(4, 9)` gave back 9, but 4 was expected. *It is the other way round. The tests in this course always put your result on the left.*
- Wrong: The function was called with the wrong numbers. *The test chooses the numbers. It called `larger` with 4 and 9 on purpose.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 9. First functions

*Exercise*

If you change nothing: 8 of 8 tests fail: “Larger finds the larger number”, “Larger works for equal numbers”, “Larger works for every i32”, “Leap years are divisible by 4”, “No leap year is missing”, “Shipping adds 1 for every kilo above 10”, “Shipping has a fixed price up to 10 kilos”, “Whole centuries are an exception”.

#### Correct: Values all the way

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
```

The app should accept it: all 8 tests pass.

#### Correct: Early return

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        return 5;
    }
    if weight <= 10 {
        return 9;
    }
    9 + (weight - 10)
}

pub fn is_leap_year(year: i32) -> bool {
    if year % 400 == 0 {
        return true;
    }
    if year % 100 == 0 {
        return false;
    }
    year % 4 == 0
}
```

The app should accept it: all 8 tests pass.

#### Correct: Let the standard library help

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Only dividing by 4

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0
}
```

The app should reject it: 2 of 8 tests fail: “No leap year is missing”, “Whole centuries are an exception”.

Why it is wrong: This is right for most years. 1900 can be divided by 4 too, but it was not a leap year.

#### Wrong: Leaving out the rule for 400

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && year % 100 != 0
}
```

The app should reject it: 2 of 8 tests fail: “No leap year is missing”, “Whole centuries are an exception”.

Why it is wrong: 2000 is a whole century, but it can be divided by 400, so it was a leap year.

#### Wrong: Using < where <= is needed

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight < 2 {
        5
    } else if weight < 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
```

The app should reject it: 1 of 8 tests fails: “Shipping has a fixed price up to 10 kilos”.

Why it is wrong: A parcel of exactly 2 kilos still belongs to the cheapest group, and one of exactly 10 kilos to the second.

#### Wrong: Adding the whole weight

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
```

The app should reject it: 1 of 8 tests fails: “Shipping adds 1 for every kilo above 10”.

Why it is wrong: Only the kilos above 10 cost extra. 11 kilos cost 10, not 20.

#### Wrong: A semicolon after the result

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b };
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: With the semicolon, the function has no result, although it promises an `i32`.

#### Wrong: Turning the comparison round

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

pub fn shipping(weight: i32) -> i32 {
    if weight <= 2 {
        5
    } else if weight <= 10 {
        9
    } else {
        9 + weight - 10
    }
}

pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
```

The app should reject it: 2 of 8 tests fail: “Larger finds the larger number”, “Larger works for every i32”.

Why it is wrong: This gives back the smaller number.

### 10. Loops

*Lesson*

**What is `sum` after this loop?**

```rust
let mut sum = 0;
for n in 0..4 {
    sum += n;
}
```

- Correct: `6`. *The range gives 0, 1, 2 and 3. The 4 is left out.*
- Wrong: `10`. *That would be `0..=4`, which includes the 4.*
- Wrong: `4`. *The loop runs four times, but it adds `n`, not 1.*
- Wrong: It does not compile, because `n` has no `mut`. *`n` is created anew in each round, so it never changes. Only `sum` changes, and that one is marked `mut`.*

**You want to try again and again until something works, and then keep the result. Which loop is made for that?**

- Correct: `loop`, with a value after `break`. *The loop has no condition at the top, and `break` hands out the result.*
- Wrong: `for`. *`for` goes through something that has items. Here you do not know how many rounds you need.*
- Wrong: `while`. *It can be done with a variable outside of the loop. Of the three loops, only `loop` can hand out a value with `break`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 11. Count and add

*Exercise*

If you change nothing: 11 of 11 tests fail: “Digit sum adds every digit”, “Digit sum copes with zeros”, “Digit sum works for every small number”, “Digit sum works for the largest number”, “Every call starts afresh”, “Steps to one can take long”, “Steps to one copes with large numbers on the way”, “Steps to one follows the example”, “Steps to one needs no step for 1”, “Steps to one works for every number up to 10 000”, “Steps to one works for other numbers”.

#### Correct: while, with a copy of the number

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        } else {
            current = current * 3 + 1;
        }
        steps += 1;
    }
    steps
}
```

The app should accept it: all 11 tests pass.

#### Correct: mut in front of the parameter

```rs
pub fn digit_sum(mut n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(mut n: u32) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { n * 3 + 1 };
        steps += 1;
    }
    steps
}
```

The app should accept it: all 11 tests pass.

#### Correct: loop, with the result after break

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    loop {
        if current == 1 {
            break steps;
        }
        current = if current % 2 == 0 { current / 2 } else { current * 3 + 1 };
        steps += 1;
    }
}
```

The app should accept it: all 11 tests pass.

#### Correct: Functions that call themselves

```rs
pub fn digit_sum(n: u32) -> u32 {
    if n == 0 { 0 } else { n % 10 + digit_sum(n / 10) }
}

pub fn steps_to_one(n: u32) -> u32 {
    if n == 1 {
        0
    } else if n % 2 == 0 {
        1 + steps_to_one(n / 2)
    } else {
        1 + steps_to_one(n * 3 + 1)
    }
}
```

The app should accept it: all 11 tests pass.

#### Wrong: Changing the parameter without mut

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut sum = 0;
    while n > 0 {
        sum += n % 10;
        n /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        } else {
            current = current * 3 + 1;
        }
        steps += 1;
    }
    steps
}
```

The app should reject it: it does not compile, with error E0384.

Why it is wrong: Parameters stay put, like any other variable.

#### Wrong: Stopping one digit too early

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest >= 10 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        } else {
            current = current * 3 + 1;
        }
        steps += 1;
    }
    steps
}
```

The app should reject it: 4 of 11 tests fail: “Digit sum adds every digit”, “Digit sum copes with zeros”, “Digit sum works for every small number”, “Digit sum works for the largest number”.

Why it is wrong: With `>= 10` the loop ends while one digit is still left, and that digit is never added.

#### Wrong: Stopping at the first zero

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest % 10 != 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        } else {
            current = current * 3 + 1;
        }
        steps += 1;
    }
    steps
}
```

The app should reject it: 2 of 11 tests fail: “Digit sum copes with zeros”, “Digit sum works for every small number”.

Why it is wrong: A zero in the middle of a number is not its end. The loop begins at the last digit, so in 10203 it never gets to the 2 and the 1.

#### Wrong: Counting the start as a step

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 1;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        } else {
            current = current * 3 + 1;
        }
        steps += 1;
    }
    steps
}
```

The app should reject it: 7 of 11 tests fail: “Every call starts afresh”, “Steps to one can take long”, “Steps to one copes with large numbers on the way”, “Steps to one follows the example”, “Steps to one needs no step for 1”, “Steps to one works for every number up to 10 000”, “Steps to one works for other numbers”.

Why it is wrong: For 1 there is nothing to do, so the count has to begin at 0.

#### Wrong: Using if twice

```rs
pub fn digit_sum(n: u32) -> u32 {
    let mut rest = n;
    let mut sum = 0;
    while rest > 0 {
        sum += rest % 10;
        rest /= 10;
    }
    sum
}

pub fn steps_to_one(n: u32) -> u32 {
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        if current % 2 == 0 {
            current /= 2;
        }
        if current % 2 == 1 {
            current = current * 3 + 1;
        }
        steps += 1;
        if steps > 1000 {
            break;
        }
    }
    steps
}
```

The app should reject it: 6 of 11 tests fail: “Every call starts afresh”, “Steps to one can take long”, “Steps to one copes with large numbers on the way”, “Steps to one follows the example”, “Steps to one works for every number up to 10 000”, “Steps to one works for other numbers”.

Why it is wrong: If the first `if` halves the number, the second one looks at the new number and may change it again in the same round. The two cases need an `else`.

### 12. Tuples and arrays

*Lesson*

**`depths` is an array with 10 values. What is the position of the last one?**

- Correct: `depths.len() - 1`, which is 9. *Positions start at 0, so the last one is one less than the length.*
- Wrong: `depths.len()`, which is 10. *This position is just past the end. Reading it panics.*
- Wrong: `depths[10]`. *This is not a position. It tries to read the value at position 10, which does not exist.*

**What is the type of `[1.5, 2.5]`?**

- Correct: `[f64; 2]`. *Two values of type `f64`. The length belongs to the type.*
- Wrong: `(f64, f64)`. *This is a tuple, written with round brackets.*
- Wrong: `[f64]`. *The length is missing. An array always knows its length.*
- Wrong: `[2; f64]`. *The type of the values comes first, and then their number.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Repair the statistics

*Exercise*

If you change nothing: 8 of 8 tests fail: “Does not round the average”, “Every call starts afresh”, “Looks at the first and the last number”, “Works at the limits”, “Works for the example”, “Works when all are above zero”, “Works when all are below zero”, “Works when all are equal”.

#### Correct: Go through the numbers, not the positions

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should accept it: all 8 tests pass.

#### Correct: Keep the positions and repair the range

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..numbers.len() {
        let number = numbers[i];
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / numbers.len() as f64)
}
```

The app should accept it: all 8 tests pass.

#### Correct: Start with the extreme values of the type

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MAX;
    let mut largest = i32::MIN;
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should accept it: all 8 tests pass.

#### Correct: Use min and max

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for number in numbers {
        smallest = smallest.min(number);
        largest = largest.max(number);
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Leaving both starts at 0

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 0;
    let mut largest = 0;
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should reject it: 6 of 8 tests fail: “Every call starts afresh”, “Looks at the first and the last number”, “Works at the limits”, “Works when all are above zero”, “Works when all are below zero”, “Works when all are equal”.

Why it is wrong: Now every number is looked at. But `smallest` still starts at 0, and no positive number is smaller than that.

#### Wrong: Leaving the division as it is

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, (sum / 5) as f64)
}
```

The app should reject it: 3 of 8 tests fail: “Does not round the average”, “Every call starts afresh”, “Works for the example”.

Why it is wrong: `sum / 5` divides two whole numbers. The part after the point is gone before `as f64` can save it.

#### Wrong: Going one position too far

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..=5 {
        let number = numbers[i];
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should reject it: 8 of 8 tests fail: “Does not round the average”, “Every call starts afresh”, “Looks at the first and the last number”, “Works at the limits”, “Works for the example”, “Works when all are above zero”, “Works when all are below zero”, “Works when all are equal”.

Why it is wrong: `0..=5` also asks for position 5. The last position is 4, so the program panics.

#### Wrong: Starting smallest at a large number, and largest at 0

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 1000;
    let mut largest = 0;
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should reject it: 2 of 8 tests fail: “Works at the limits”, “Works when all are below zero”.

Why it is wrong: The smallest is right now. But if all numbers are below zero, 0 is larger than any of them, although it is not in the array.

#### Wrong: Still leaving out the first number

```rs
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 1..5 {
        let number = numbers[i];
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}
```

The app should reject it: 8 of 8 tests fail: “Does not round the average”, “Every call starts afresh”, “Looks at the first and the last number”, “Works at the limits”, “Works for the example”, “Works when all are above zero”, “Works when all are below zero”, “Works when all are equal”.

Why it is wrong: The start is right, so the smallest and the largest are too. But the first number is missing from the sum.

### 14. Syntax check

*Quiz*

The pass mark is 7 of 8. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **Which variables need `mut`?**
   
   ```rust
   let start = 10;
   let step = 3;
   let position = start;
   while position < 100 {
       position += step;
   }
   ```
   
   - Correct: Only `position`. *It is the only one that gets a new value after its `let`.*
   - Wrong: `position` and `step`. *`step` is read in every round, but it never changes.*
   - Wrong: All three. *`start` and `step` keep their first value.*
   - Wrong: None. *`position += step` gives `position` a new value.*

2. **The compiler says: expected `bool`, found `()`. What do you look for?**
   
   - Correct: A semicolon after the last line of a function. *With the semicolon, the function has no result. `()` stands for nothing.*
   - Wrong: A missing pair of round brackets. *`()` in this message is a type. It means that there is no value.*
   - Wrong: A condition that is always false. *The compiler does not judge what a condition gives, only what type it has.*

3. **`a` is 3 and `b` is 4, both `i32`. Which one gives the exact average?**
   
   - Correct: `(a + b) as f64 / 2.0`. *The sum, 7, is converted before it is divided. The result is 3.5.*
   - Wrong: `((a + b) / 2) as f64`. *The division of two whole numbers gives 3, and `as f64` cannot bring back the rest.*
   - Wrong: `(a + b) / 2`. *Whole numbers in, whole number out: 3.*
   - Wrong: `(a + b) / 2.0`. *An `i32` cannot be divided by an `f64`. This does not compile.*

4. **Connect each piece of code to what happens.**
   
   - A `u8` parameter holds 255, and you add 1, in a debug build goes to: It panics while running
   - You read a variable outside of its block goes to: It does not compile
   - You create a variable and never use it goes to: It runs, with a warning
   - `7 / 2` goes to: It runs, and the rest is dropped
   
   Why: The compiler refuses what it can be sure about. What depends on values that are only known later is checked while the program runs.

5. **How often does the body of `for i in 2..6` run?**
   
   - Correct: 4 times. *For 2, 3, 4 and 5.*
   - Wrong: 5 times. *That would be `2..=6`.*
   - Wrong: 6 times. *The 6 is where the range ends, not the number of rounds.*
   - Wrong: 3 times. *The start of a range is included.*

6. **Does this compile?**
   
   ```rust
   let count = "3";
   let count = 3;
   ```
   
   - Correct: Yes, there are two variables with the same name. *The second `let` creates a new variable. It may have a different type.*
   - Wrong: No, the type changed. *The type of a variable cannot change, but these are two variables.*
   - Wrong: No, `mut` is missing. *`mut` is for giving the same variable a new value. Nothing is changed here.*

7. **From module 1: you are working on a program and want to see whether it still compiles, as quickly as possible. What do you type?**
   
   - Correct: `cargo check`. *It checks nearly everything, but does not produce a program.*
   - Wrong: `cargo run`. *This also produces the program and starts it.*
   - Wrong: `cargo build --release`. *This is the slowest, because the program is also made fast.*

8. **From module 1: what do you know from this part of a message?**
   
   ```
    --> src/main.rs:14:9
   ```
   
   - Correct: The compiler noticed the problem in line 14, at character 9. *First the line, then the column. The mistake is there or a little earlier.*
   - Wrong: There are 14 errors, and this is number 9. *The numbers are a place in the file.*
   - Wrong: The problem is in line 9. *The line comes first, and then the column.*

## Stack and heap

### 1. What a value takes up

*Lesson*

**How many bytes does an array of the type `[f64; 10]` take?**

- Correct: 80. *Ten numbers of 8 bytes, side by side, with nothing in between.*
- Wrong: 10. *That is how many numbers there are. Each of them takes 8 bytes.*
- Wrong: 88, because the length is stored too. *The length is part of the type. The compiler knows it, so it is not stored with the array.*
- Wrong: It depends on the numbers. *The size depends only on the type.*

**`a` is an `i32` with the value 1. `b` is an `i32` with the value 2 000 000 000. Which one takes more memory?**

- Correct: Both take the same. *The type decides, and both are `i32`: 4 bytes each.*
- Wrong: `b`, because its number is larger. *All 4 bytes are always there. For a small number, most of the bits are simply 0.*
- Wrong: You cannot know before the program runs. *The compiler knows, because it knows the types.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Calls stack up

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 10 of 10, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
18 litres
```

### 3. What the stack can't hold

*Lesson*

**A program reads a list of names from a file. Nobody knows beforehand how long it is. Where do the names go?**

- Correct: On the heap. *The size is only known while the program runs.*
- Wrong: On the stack, in an array. *The length of an array has to be known when the program is compiled.*
- Wrong: On the stack, and the frame grows with the list. *The compiler decides the size of a frame, and it never changes.*

**A block of one million bytes is on the heap. What does the program need on the stack to reach it?**

- Correct: Its address, which takes 8 bytes. *An address has the same size, whatever it leads to.*
- Wrong: One million bytes. *They are on the heap. The stack only has to know where.*
- Wrong: Nothing. *Then the program would not know where the block is.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. A String in two places

*Lesson*

**`word` was made with `String::from("boat")`. Connect each part to what it says.**

- The pointer goes to: Where the text begins
- The length goes to: How many bytes the text has now
- The capacity goes to: How many bytes fit before a bigger block is needed

Why: All three are on the stack. Only the text itself is on the heap.

**A `String` holds a book with a million bytes. How much of the stack does the variable take?**

- Correct: 24 bytes. *A pointer, a length and a capacity, 8 bytes each. The book is on the heap.*
- Wrong: One million bytes. *The text is on the heap.*
- Wrong: 8 bytes. *That would be the pointer alone. The length and the capacity are there too.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. Build text piece by piece

*Exercise*

If you change nothing: 7 of 7 tests fail: “Bar can be empty or full”, “Bar shows both parts”, “Bar works for every width up to 50”, “Countdown counts down to go”, “Countdown from 0 is only go”, “Countdown works for every number up to 100”, “Countdown works with longer numbers”.

#### Correct: Add piece by piece

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
```

The app should accept it: all 7 tests pass.

#### Correct: Make a new String each time

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::from("Go!");
    for n in 1..=from {
        text = format!("{n} {text}");
    }
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut inside = String::new();
    for i in 0..width {
        let mark = if i < filled { '#' } else { '-' };
        inside = format!("{inside}{mark}");
    }
    format!("[{inside}]")
}
```

The app should accept it: all 7 tests pass.

#### Correct: Count with while

```rs
pub fn countdown(mut from: u32) -> String {
    let mut text = String::new();
    while from > 0 {
        text.push_str(&format!("{from} "));
        from -= 1;
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    while text.len() <= filled {
        text.push('#');
    }
    while text.len() <= width {
        text.push('-');
    }
    text.push(']');
    text
}
```

The app should accept it: all 7 tests pass.

#### Correct: Let repeat do the work

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let marks = "#".repeat(filled);
    let rest = "-".repeat(width - filled);
    format!("[{marks}{rest}]")
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Forgetting mut

```rs
pub fn countdown(from: u32) -> String {
    let text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
```

The app should reject it: it does not compile, with error E0596.

Why it is wrong: Adding to a `String` changes it, so the variable needs `mut`.

#### Wrong: Counting up

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in 1..=from {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
```

The app should reject it: 3 of 7 tests fail: “Countdown counts down to go”, “Countdown works for every number up to 100”, “Countdown works with longer numbers”.

Why it is wrong: Without `.rev()`, the range goes from 1 upwards.

#### Wrong: Leaving out the first number

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
```

The app should reject it: 3 of 7 tests fail: “Countdown counts down to go”, “Countdown works for every number up to 100”, “Countdown works with longer numbers”.

Why it is wrong: `1..from` stops before `from`. To include it, write `1..=from`.

#### Wrong: Counting to 0

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (0..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i < filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
```

The app should reject it: 4 of 7 tests fail: “Countdown counts down to go”, “Countdown from 0 is only go”, “Countdown works for every number up to 100”, “Countdown works with longer numbers”.

Why it is wrong: The countdown ends at 1. Here a 0 comes before `Go!`.

#### Wrong: One mark too many

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for i in 0..width {
        if i <= filled {
            text.push('#');
        } else {
            text.push('-');
        }
    }
    text.push(']');
    text
}
```

The app should reject it: 3 of 7 tests fail: “Bar can be empty or full”, “Bar shows both parts”, “Bar works for every width up to 50”.

Why it is wrong: Positions start at 0, so the first `filled` positions are those with `i < filled`. With `<=` there is one more.

#### Wrong: Drawing the rest at full width

```rs
pub fn countdown(from: u32) -> String {
    let mut text = String::new();
    for n in (1..=from).rev() {
        text.push_str(&format!("{n} "));
    }
    text.push_str("Go!");
    text
}

pub fn bar(filled: usize, width: usize) -> String {
    let mut text = String::from("[");
    for _ in 0..filled {
        text.push('#');
    }
    for _ in 0..width {
        text.push('-');
    }
    text.push(']');
    text
}
```

The app should reject it: 3 of 7 tests fail: “Bar can be empty or full”, “Bar shows both parts”, “Bar works for every width up to 50”.

Why it is wrong: The `-` only fill what is left, so there are `width - filled` of them.

### 6. Text outgrows its place

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
tides in!
```

### 7. A list that grows

*Lesson*

**You collect the temperatures of a day, and nobody knows how many there will be. What do you use?**

- Correct: `Vec<f64>`. *It grows as you add values.*
- Wrong: `[f64; 24]`. *This array always has 24 values, no more and no less.*
- Wrong: `(f64, f64)`. *A tuple of two numbers. Its length is fixed too.*

**A `Vec<i32>` has length 4 and capacity 4. What happens when you `push` a fifth value?**

- Correct: The list gets a larger block, and all five values stand in it one after the other. *There is no room left, so it needs a larger block. The length and the capacity change, and often the values move and the pointer changes too.*
- Wrong: The program panics. *That would happen if you read a position that is not there. `push` makes room when it has to.*
- Wrong: The fifth value goes to another place, and the list has two parts. *The values always stand one after the other in a single block. That is why all of them may have to move.*
- Wrong: The fifth value replaces the last one. *`push` never throws anything away.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Build a list

*Exercise*

If you change nothing: 8 of 8 tests fail: “Multiples are in order”, “Multiples can be many”, “Multiples can be none”, “Running total adds as it goes”, “Running total can go down”, “Running total of nothing is nothing”, “Running total works for a long list”, “Running total works for a mixed list”.

#### Correct: Push in a loop

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}
```

The app should accept it: all 8 tests pass.

#### Correct: Change the list you were given

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = vec![of; count];
    for i in 1..count {
        list[i] = list[i - 1] + of;
    }
    list
}

pub fn running_total(mut numbers: Vec<i32>) -> Vec<i32> {
    for i in 1..numbers.len() {
        numbers[i] += numbers[i - 1];
    }
    numbers
}
```

The app should accept it: all 8 tests pass.

#### Correct: Ask for the room at once

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::with_capacity(count);
    let mut next = of;
    while list.len() < count {
        list.push(next);
        next += of;
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::with_capacity(numbers.len());
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Multiplying different types

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}
```

The app should reject it: it does not compile, with error E0308, E0277.

Why it is wrong: `i` is a `usize` like `count`, and `of` is an `i32`.

#### Wrong: Starting at 0

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 0..count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}
```

The app should reject it: 2 of 8 tests fail: “Multiples are in order”, “Multiples can be many”.

Why it is wrong: The first multiple is the number itself, not 0.

#### Wrong: One too few

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
        totals.push(sum);
    }
    totals
}
```

The app should reject it: 2 of 8 tests fail: “Multiples are in order”, “Multiples can be many”.

Why it is wrong: `1..count` leaves out the last one.

#### Wrong: Pushing before adding

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        totals.push(sum);
        sum += number;
    }
    totals
}
```

The app should reject it: 4 of 8 tests fail: “Running total adds as it goes”, “Running total can go down”, “Running total works for a long list”, “Running total works for a mixed list”.

Why it is wrong: Then every position holds the sum of the numbers *before* it.

#### Wrong: Only the grand total

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = Vec::new();
    let mut sum = 0;
    for number in numbers {
        sum += number;
    }
    totals.push(sum);
    totals
}
```

The app should reject it: 5 of 8 tests fail: “Running total adds as it goes”, “Running total can go down”, “Running total of nothing is nothing”, “Running total works for a long list”, “Running total works for a mixed list”.

Why it is wrong: The task asks for the sum at each position, not only at the end.

#### Wrong: Reading the first number without looking

```rs
pub fn multiples(of: i32, count: usize) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=count {
        list.push(of * i as i32);
    }
    list
}

pub fn running_total(numbers: Vec<i32>) -> Vec<i32> {
    let mut totals = vec![numbers[0]];
    for i in 1..numbers.len() {
        totals.push(totals[i - 1] + numbers[i]);
    }
    totals
}
```

The app should reject it: 1 of 8 tests fails: “Running total of nothing is nothing”.

Why it is wrong: That works until somebody gives you an empty list. Then position 0 is not there, and the program panics.

### 9. Who gives it back?

*Lesson*

**Connect each mistake to its name.**

- A block is freed, and somebody still reads it goes to: Use after free
- A block is never freed, although nobody can reach it goes to: Memory leak
- Two parts of the program free the same block goes to: Double free

Why: Each of them is about the moment of freeing: never, too early, or twice.

**Who works out where in a Rust program a block on the heap has to be freed?**

- Correct: The compiler, before the program runs. *It works out the right place and puts the freeing there. Nothing has to search for unused blocks while the program runs.*
- Wrong: A garbage collector, while the program runs. *Rust has none.*
- Wrong: You. Every block needs a line from you that frees it. *You can free a block early, but you never have to, and you cannot forget it or do it twice.*
- Wrong: Nobody. The memory comes back when the program ends. *It does then, but Rust does not wait that long.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Stack or heap?

*Quiz*

The pass mark is 7 of 8. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **Connect each value to where it is kept. Two of them belong in the same place.**
   
   - The number in `let n = 7;` goes to: On the stack
   - The letters of a `String` goes to: On the heap
   - The length of a `String` goes to: On the stack
   
   Why: Whatever has a fixed size can stay in the frame. Text and lists that can grow keep their contents on the heap.

2. **A function has the variable `let floor = 9;`. What happens to it when the function ends?**
   
   - Correct: It is gone, together with the frame of the function. *A frame only exists while its function is running.*
   - Wrong: It stays in memory until the program ends. *A frame does not wait for that. It goes as soon as its function ends.*
   - Wrong: It moves to the heap. *Nothing moves there by itself.*

3. **`main` calls `sail`, and `sail` calls `steer`. While `steer` is running, how many frames are on the stack?**
   
   - Correct: Three. *`main` and `sail` are waiting. Their frames and variables stay where they are.*
   - Wrong: One, because only `steer` is running. *The other two have not finished, so they still need their variables.*
   - Wrong: Two. *Count `main` as well. It is a function like any other.*

4. **A full `String` moves to a block that is larger than it needs right now. What is that good for?**
   
   - Correct: The next additions fit without moving again. *Moving means asking for a block and copying everything. With spare room, that happens rarely.*
   - Wrong: It protects the text from other programs. *That is not what the capacity is for.*
   - Wrong: The length has to be an even number. *There is no such rule. The length is however long the text is.*

5. **What is the difference between `[i32; 3]` and `Vec<i32>`?**
   
   - Correct: The array has a fixed length, and the `Vec` can grow. *The length of the array is part of its type. The `Vec` keeps its values on the heap.*
   - Wrong: The `Vec` can hold values of different types. *All values in a `Vec` have the same type. Here it is `i32`.*
   - Wrong: The array starts counting at 1. *Both start at 0.*
   - Wrong: Only the array stops you from reading past the end. *Both check every position and panic if it is not there.*

6. **A program runs for weeks and needs more and more memory, although it always does the same thing. Which mistake does this look like?**
   
   - Correct: A memory leak. *Blocks that nobody uses are never freed.*
   - Wrong: A double free. *That damages the heap. It does not make a program grow.*
   - Wrong: A stack overflow. *That stops the program at once, usually because a function keeps calling itself.*

7. **From module 2: what does this print?**
   
   ```rust
   let mut text = String::new();
   for i in 1..4 {
       text.push_str(&format!("{i}"));
   }
   println!("{text}");
   ```
   
   - Correct: `123`. *The range leaves out its end, so the loop runs for 1, 2 and 3.*
   - Wrong: `1234`. *For that, the range would have to be `1..=4`.*
   - Wrong: `6`. *`format!` makes texts, and they are joined, not added up.*

8. **From module 2: why does this function not compile?**
   
   ```rust
   fn shout(text: String) -> String {
       format!("{text}!");
   }
   ```
   
   - Correct: The semicolon throws the result away. *Without the semicolon, the new text is the value of the function.*
   - Wrong: `text` is not marked `mut`. *The function does not change `text`. It only reads it.*
   - Wrong: `format!` prints and gives nothing back. *`println!` prints. `format!` gives back a `String`.*
