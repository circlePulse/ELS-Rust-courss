# Answer sheet: Rust

This sheet is for testing the app. It gives away every answer, so put it aside when you want to learn.

To try a code answer, select everything in the editor, paste the answer over it, and press **Check my answer**. A line in the sheet such as “2 of 4 tests fail” should match what you see. If the app disagrees with this sheet, the app is wrong, and that is worth reporting.

The file is written by `npm run answers`, which ran every code answer below through the app's own checks and noted what came back.

## Toolchain and Cargo

### 1. Install Rust

*Lesson*

**A new version of Rust is out. Which tool installs it?**

- Correct: `rustup`. *`rustup` manages Rust itself. The command is `rustup update`.*
- Wrong: `cargo`. *Cargo manages your projects and the libraries they use, not Rust itself.*
- Wrong: `rustc`. *`rustc` is the compiler. It is one of the things that gets updated.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Your first program

*Lesson*

**What does this print?**

```rust
let a = 3;
println!("{a} + {a} = {}", a + a);
```

- Correct: `3 + 3 = 6`. *`{a}` is replaced by the value of `a`. The empty braces are filled with the expression after the string, `a + a`.*
- Wrong: `6 = 6`. *The `+` is part of the string and not between braces, so it is printed as it is.*
- Wrong: `{a} + {a} = 6`. *`println!` fills in every name between braces, not only the empty ones.*
- Wrong: `3 + 3 = {}`. *The empty braces are filled with the value after the string.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. Compiling and running

*Lesson*

**A program prints `Start` in line 2. Line 900 uses a name that does not exist. What do you see when you try to run it?**

- Correct: Only a message from the compiler. *The whole program is checked first. A single error anywhere means that there is no program to run.*
- Wrong: `Start`, and then an error. *The program would have to start before line 900 was checked. Rust checks everything first.*
- Wrong: `Start`, and line 900 is skipped. *Rust never skips a line with an error.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. Cargo projects

*Lesson*

**You changed twenty lines and only want to know whether they compile. Which command is made for that?**

- Correct: `cargo check`. *It checks nearly everything and leaves out the slow part, which is producing the program.*
- Wrong: `cargo build`. *This tells you too, but it also produces a program that you don't need yet.*
- Wrong: `cargo build --release`. *This is the slowest one, because it also optimises the program.*
- Wrong: `cargo new`. *This creates a new project.*

**You delete the folder `target`. What is lost?**

- Correct: Nothing that you wrote. *`target` only contains what Cargo produced. The next `cargo run` creates it again and takes a little longer.*
- Wrong: Your code. *Your code is in `src`.*
- Wrong: The list of libraries that the project needs. *That list is in `Cargo.toml`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. Reading compiler errors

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
- Wrong: Line 3. *Nothing is wrong with line 3. It is only the place where the compiler noticed that something was missing.*

**What is missing in this program?**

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

- Correct: A `!` after `println` in line 3. *`println!` is a macro. Without the `!`, Rust looks for a function with that name and doesn't find one.*
- Wrong: A function called `println`, written by you. *That would get rid of the message, but Rust already has what you need. The `help` shows how to write it.*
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

- Correct: In line 2. *The closing quote is missing after `six`. So the string continues up to the next quote, in line 3. From there on, the compiler reads strings as code and code as strings.*
- Wrong: In line 3, at the word `noon`. *Line 3 is correct. Look at the quotes in the line above.*
- Wrong: In line 4. *The closing brace is correct. Look for a quote that is missing.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Fix three compiler errors

*Exercise*

If you change nothing: “It does not compile yet”.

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

#### Correct: Use print! with a newline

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

Why it is wrong: The compiler suggests `print!`, which is one letter away. `println!` is just as close. `print!` exists, but it doesn't start a new line afterwards, so both sentences end up on one line.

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

The app should reject it: “It does not compile yet”.

Why it is wrong: The name `harbor` is still unknown. As long as one error is left, there is no program.

#### Wrong: Printing the braces

```rs
fn main() {
    let boat = "Alma";
    let crew = 4;
    println!("The {boat} sails with a crew of {crew}.");
    println!("It leaves from {{harbour}}.");
}
```

The app should reject it: “Expected it to print "The Alma sails with a crew of 4.\nIt leaves from Vlissingen.", but it printed "The Alma sails with a crew of 4.\nIt leaves from {harbour}."”.

Why it is wrong: With doubled braces, `println!` prints a brace instead of the value of the variable.

### 7. Cause an error on purpose

*Exercise*

If you change nothing: “It should be refused by the compiler, but it ran”.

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

#### Correct: Use a variable before it is created

```rs
fn main() {
    println!("The tide is {tide}.");
    let tide = "high";
    let depth = 7;
    println!("The water is {depth} metres deep.");
}
```

The app should accept it: “Correct”.

#### Wrong: Changing only the string

```rs
fn main() {
    let tide = "low";
    let depth = 2;
    println!("The tied is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should reject it: “It should be refused by the compiler, but it ran”.

Why it is wrong: You can put any words outside the braces, so the program still compiles.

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

Why it is wrong: This is a different error, and one without a code: the end of the statement is missing.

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

Why it is wrong: `println!` is a macro. An unknown macro is an error without a code. The task asks for a variable or a function.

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

#### Wrong: Creating a variable that is never used

```rs
fn main() {
    let tide = "high";
    let depth = 7;
    let spare = 1;
    println!("The tide is {tide}.");
    println!("The water is {depth} metres deep.");
}
```

The app should reject it: “It should be refused by the compiler, but it ran”.

Why it is wrong: That is only a warning. The program is still compiled, and it runs.

### 8. Write a program from scratch

*Exercise*

If you change nothing: “It does not compile yet”.

#### Correct: Calculate where it is printed

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates * weight);
}
```

The app should accept it: “Correct”.

#### Correct: Store the result in a variable

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    let total = crates * weight;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {total} kilos.");
}
```

The app should accept it: “Correct”.

#### Wrong: println without the !

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println("The {boat} carries {crates} crates.");
    println("Each crate weighs {weight} kilos.");
    println("Together that is {} kilos.", crates * weight);
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: Rust looks for a function called `println` and doesn't find one. `println!` is a macro.

#### Wrong: Leaving out main

```rs
let boat = "Meeuw";
let crates = 8;
let weight = 25;
println!("The {boat} carries {crates} crates.");
println!("Each crate weighs {weight} kilos.");
println!("Together that is {} kilos.", crates * weight);
```

The app should reject it: “It does not compile yet”.

Why it is wrong: The lines are correct, but they are not inside a function. A program needs a `main` to start in.

#### Wrong: A calculation between the braces

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {crates * weight} kilos.");
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: Only a name can go there. Leave the braces empty and write the calculation after the string.

#### Wrong: Adding instead of multiplying

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {boat} carries {crates} crates.");
    println!("Each crate weighs {weight} kilos.");
    println!("Together that is {} kilos.", crates + weight);
}
```

The app should reject it: “Expected it to print "The Meeuw carries 8 crates.\nEach crate weighs 25 kilos.\nTogether that is 200 kilos.", but it printed "The Meeuw carries 8 crates.\nEach crate weighs 25 kilos.\nTogether that is 33 kilos."”.

Why it is wrong: 8 crates of 25 kilos are 200 kilos, not 33.

#### Wrong: print! instead of println!

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    print!("The {boat} carries {crates} crates.");
    print!("Each crate weighs {weight} kilos.");
    print!("Together that is {} kilos.", crates * weight);
}
```

The app should reject it: “Expected it to print "The Meeuw carries 8 crates.\nEach crate weighs 25 kilos.\nTogether that is 200 kilos.", but it printed "The Meeuw carries 8 crates.Each crate weighs 25 kilos.Together that is 200 kilos."”.

Why it is wrong: `print!` doesn't start a new line, so all three sentences end up on one line.

### 9. Quiz: Toolchain and Cargo

*Quiz*

The pass mark is 5 of 6. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **Connect each message to its cause.**
   
   - cannot find value `dept` in this scope goes to: A name is misspelled, or was never created
   - expected `;`, found `println` goes to: The semicolon is missing in the line above
   - unterminated double quote string goes to: The closing quote of a string is missing
   - warning: unused variable: `spare` goes to: The program runs, but a variable is never used
   
   Why: The first line of a message usually tells you which kind of mistake to look for.

2. **Connect each command to what it does.**
   
   - `cargo new tide` goes to: Creates a folder with a small program in it
   - `cargo check` goes to: Checks whether the code compiles, and doesn't create a program
   - `cargo run` goes to: Compiles the project if needed, then starts the program
   - `cargo build --release` goes to: Creates an optimised program, but doesn't start it
   
   Why: While you work, `cargo check` and `cargo run` are the two you need most.

3. **You change one line, and suddenly the compiler reports eleven errors. What do you do first?**
   
   - Correct: Fix the first one and compile again. *One mistake often causes several messages. After the first fix, many of the others may be gone.*
   - Wrong: Fix the last one, because it is closest on the screen. *Later messages are often caused by an earlier mistake.*
   - Wrong: Read all eleven before you change anything. *Many of them may have the same cause, so this usually takes longer than fixing the first one.*

4. **The compiler adds a line that starts with `help`. What is it?**
   
   - Correct: A suggestion, which is often right. *The compiler knows the rules of Rust, but not your intention. Read the suggestion before you use it.*
   - Wrong: The correct solution. *It usually makes the code compile, but the program may not do what you want.*
   - Wrong: A second error, which you also have to fix. *It belongs to the error above it.*

5. **The compiler reports one error in your program, in the last line. Which lines of the program's output do you see?**
   
   - Correct: None. *If there is an error anywhere, the compiler produces no program.*
   - Wrong: All except the last. *The compiler checks the whole program before any of it runs.*
   - Wrong: All of them. *That is what happens with a warning. With an error, there is no program to run.*

6. **Where does a Cargo project keep the code that you write?**
   
   - Correct: `src`. *The program starts in `src/main.rs`.*
   - Wrong: `target`. *That is where Cargo puts the compiled programs.*
   - Wrong: `Cargo.toml`. *This file describes the project. It contains no Rust code.*

## Rust syntax, fast

### 1. Variables, mut and shadowing

*Lesson*

**Which of these compile and print `6`?**

- Correct: `let mut n = 5; n = 6; println!("{n}");`. *`mut` allows you to assign a new value.*
- Correct: `let n = 5; let n = 6; println!("{n}");`. *The second `let` creates a new variable that shadows the first one.*
- Wrong: `let n = 5; n = 6; println!("{n}");`. *Without `mut`, you can't assign to `n` again.*
- Wrong: `let n = 5; { let n = 6; } println!("{n}");`. *The inner `n` is only in scope inside the block. After it, the name refers to the outer `n` again, which is still 5.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Shadowing and blocks

*Predict*

**What does it print?**

- Correct: `inside: 20`, then `outside: 2`. *The third `boats` is calculated from the second one, and is only in scope inside the block. After the block, the name refers to the second one again.*
- Wrong: `inside: 20`, then `outside: 20`. *That would be right if line 5 changed the variable. But it starts with `let`, so it creates a new one that ends with the block.*
- Wrong: `inside: 10`, then `outside: 1`. *Line 3 already created a second `boats` with the value 2. From there on, the name refers to that one.*
- Wrong: Nothing, because it does not compile. *Without `mut` you can't assign to a variable again, but nothing is reassigned here. Each `let` creates a new variable.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
inside: 20
outside: 2
```

### 3. Number types

*Lesson*

**You count the visitors of a website. This year there may be several billion. Which integer type has room for that?**

- Correct: `u64`. *It is never negative, and with 64 bits it goes far beyond what you will ever need.*
- Wrong: `i32`. *Its limit is about 2.1 billion.*
- Wrong: `u8`. *Its limit is 255.*
- Wrong: `f64`. *It would be large enough, but it isn't an integer type. Use an integer to count things: it is always exact.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. Converting numbers

*Lesson*

**`n` is an `i32` with the value 5. Which one gives `2.5`?**

- Correct: `n as f64 / 2.0`. *`n` is converted first, and then one `f64` is divided by another.*
- Wrong: `n / 2`. *Both are integers, so the result is an integer too: 2.*
- Wrong: `(n / 2) as f64`. *The division comes first and gives 2. Converting 2 doesn't bring back what was dropped.*
- Wrong: `n / 2.0`. *You can't divide an `i32` by an `f64`, so this doesn't compile.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. Repair the ticket prices

*Exercise*

If you change nothing: “It does not compile yet”.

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

#### Wrong: Converting the prices to integers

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

Why it is wrong: Now everything is an integer and it compiles, but `as i32` cuts 12.5 down to 12 and 6.25 down to 6. The family pays too little.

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

Why it is wrong: The total is right, but one integer is divided by another. The part after the decimal point is gone before `as f64` can save it.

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

The app should reject it: “It does not compile yet”.

Why it is wrong: Now the sum is an `i32`, as `people` asks. But an integer still can't be multiplied by a price.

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

The app should reject it: “It does not compile yet”.

Why it is wrong: The multiplications are repaired. But the sum of two `u8` values is a `u8` too, and `people` asks for an `i32`.

### 6. Functions and return values

*Lesson*

**A function takes a depth in metres and returns whether it is safe. Which signature is correct?**

- Correct: `fn is_safe(depth: f64) -> bool`. *The parameter has a type, and the function returns `true` or `false`.*
- Wrong: `fn is_safe(depth) -> bool`. *A parameter always needs a type.*
- Wrong: `fn is_safe(depth: f64)`. *Without `->`, the function returns nothing.*
- Wrong: `fn is_safe(f64 depth) -> bool`. *In Rust, the name comes first, then a colon, then the type.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 7. One more than the maximum

*Predict*

**What happens when you run this in a debug build, which is what this app uses?**

- Correct: It prints `255`, then it panics. *The second call needs 256, which doesn't fit into a `u8`. A debug build checks every addition and stops the program instead of continuing with a wrong number.*
- Wrong: It prints `255`, then `256`. *256 doesn't fit into one byte. A value never changes its type to make room.*
- Wrong: It prints `255`, then `0`. *That is what a release build does. A debug build checks for overflow.*
- Wrong: It does not compile. *Inside `one_more`, the compiler only knows that `n` is some `u8`. For most values, adding one is fine.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the crash.

### 8. if as a condition and as a value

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
- Wrong: `5`. *This is the value of `b`. There is one more line after it.*
- Wrong: `()`. *That would be right with a semicolon after `b * 2`. The one after the closing brace belongs to `let n = ...`.*

**`x` is an `i32`. Which of these compiles?**

- Correct: `let sign = if x < 0 { -1 } else { 1 };`. *Both branches are integers, and every case is covered.*
- Wrong: `let sign = if x < 0 { -1 };`. *What would `sign` be if `x` is 5? The `else` is missing.*
- Wrong: `let sign = if x < 0 { -1 } else { "plus" };`. *One branch is an integer and the other a string. `sign` can only have one type.*

**What does `fee(10)` return?**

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
- Wrong: `0`. *`>` means greater than. To include 10, you would write `>=`.*
- Wrong: `50`. *This line is only reached if no `return` came before it.*
- Wrong: `20`, and then `50`. *`return` ends the function, so nothing after it runs.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 9. How your answers are checked

*Lesson*

**A test fails with this message. What happened?**

```
assertion `left == right` failed: larger(4, 9)
  left: 4
 right: 9
```

- Correct: `larger(4, 9)` returned 4, but 9 was expected. *`left` is what your function returned, and `right` is what the test expected.*
- Wrong: `larger(4, 9)` returned 9, but 4 was expected. *It is the other way round. The tests in this course always put your result on the left.*
- Wrong: The function was called with the wrong arguments. *The test chooses the arguments. It called `larger` with 4 and 9 on purpose.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. First functions

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (larger_finds_the_larger_number, larger_works_for_equal_numbers, larger_works_for_every_i32, E0432).

#### Correct: One function uses the other

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should accept it: all 6 tests pass.

#### Correct: The method max

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    a.max(b)
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}
```

The app should accept it: all 6 tests pass.

#### Wrong: A semicolon after the result

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b };
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: With the semicolon, the function returns `()`, although its signature promises an `i32`.

#### Wrong: Turning the comparison round

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: 5 of 6 tests fail: “Larger finds the larger number”, “Larger works for every i32”, “Largest finds the largest of three”, “Largest works for equal numbers”, “Largest works for every i32”.

Why it is wrong: This returns the smaller number.

#### Wrong: Leaving out the third number

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, b)
}
```

The app should reject it: 2 of 6 tests fail: “Largest finds the largest of three”, “Largest works for every i32”.

Why it is wrong: This is right as long as `c` is not the largest. `largest(4, 7, 9)` has to be 9.

#### Wrong: Forgetting that numbers can be equal

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a > b && a > c {
        a
    } else if b > a && b > c {
        b
    } else {
        c
    }
}
```

The app should reject it: 2 of 6 tests fail: “Largest works for equal numbers”, “Largest works for every i32”.

Why it is wrong: For `largest(9, 9, 4)`, neither of the first two is larger than the other, so the last case returns the 4.

#### Wrong: A function without pub

```rs
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0603).

Why it is wrong: Without `pub`, only the code in the same file can use the function. The tests are in another file.

### 11. Prices and leap years

*Exercise*

If you change nothing: 5 of 5 tests fail: “Leap years are divisible by 4”, “No leap year is missing”, “Shipping adds 1 for every kilo above 10”, “Shipping has a fixed price up to 10 kilos”, “Whole centuries are an exception”.

#### Correct: One expression for each function

```rs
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

The app should accept it: all 5 tests pass.

#### Correct: Return early

```rs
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

The app should accept it: all 5 tests pass.

#### Wrong: Only checking for 4

```rs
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

The app should reject it: 2 of 5 tests fail: “No leap year is missing”, “Whole centuries are an exception”.

Why it is wrong: This is right for most years. 1900 is divisible by 4 too, but it was not a leap year.

#### Wrong: Leaving out the rule for 400

```rs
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

The app should reject it: 2 of 5 tests fail: “No leap year is missing”, “Whole centuries are an exception”.

Why it is wrong: 2000 is divisible by 100, but also by 400, so it was a leap year.

#### Wrong: Using < where <= is needed

```rs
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

The app should reject it: 1 of 5 tests fails: “Shipping has a fixed price up to 10 kilos”.

Why it is wrong: A parcel of exactly 2 kilos still belongs to the cheapest group, and one of exactly 10 kilos to the second.

#### Wrong: Adding the whole weight

```rs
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

The app should reject it: 1 of 5 tests fails: “Shipping adds 1 for every kilo above 10”.

Why it is wrong: Only the kilos above 10 cost extra. 11 kilos cost 10, not 20.

### 12. for and while loops

*Lesson*

**What is `sum` after this loop?**

```rust
let mut sum = 0;
for n in 0..4 {
    sum += n;
}
```

- Correct: `6`. *The range gives 0, 1, 2 and 3. The 4 is not included.*
- Wrong: `10`. *That would be `0..=4`, which includes the 4.*
- Wrong: `4`. *The loop runs four times, but it adds `n`, not 1.*
- Wrong: It does not compile, because `n` has no `mut`. *Every iteration creates a new `n`, so it is never reassigned. Only `sum` changes, and it is marked `mut`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Counting with loops

*Exercise*

If you change nothing: 11 of 11 tests fail: “Digit sum adds every digit”, “Digit sum copes with zeros”, “Digit sum works for every small number”, “Digit sum works for the largest number”, “Every call starts afresh”, “Steps to one can take long”, “Steps to one copes with large numbers on the way”, “Steps to one follows the example”, “Steps to one needs no step for 1”, “Steps to one works for every number up to 10 000”, “Steps to one works for other numbers”.

#### Correct: Copy the number into a mutable variable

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

#### Correct: Make the parameter mutable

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

Why it is wrong: Parameters are immutable, like any other variable without `mut`.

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

Why it is wrong: If the first `if` halves the number, the second one checks the new number and may change it again in the same iteration. The two cases need an `else`.

### 14. loop, break and labels

*Lesson*

**You want to try something again and again until it works, and then keep the result. Which loop is made for that?**

- Correct: `loop`, with a value after `break`. *You don't know how many attempts you need, and `break` returns the result.*
- Wrong: `for`. *A `for` loop goes through a range or a collection. Here you don't know how many iterations you need.*
- Wrong: `while`. *It can be done, with a mutable variable outside of the loop. Only `loop` can return a value with `break`.*

**What is the value of `x`?**

```rust
let mut n = 1;
let x = loop {
    n *= 2;
    if n > 10 {
        break n - 1;
    }
};
```

- Correct: `15`. *`n` becomes 2, 4, 8 and 16. 16 is greater than 10, so the loop ends with the value 16 - 1.*
- Wrong: `16`. *This is the value of `n`. The value of the loop is what stands after `break`.*
- Wrong: `10`. *The loop ends when `n` is greater than 10, but `n` never is exactly 10.*
- Wrong: `()`. *That would be the value with a plain `break`. Here there is an expression after it.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 15. Searching with loops

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Stop at the first match

```rs
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}
```

The app should accept it: all 7 tests pass.

#### Correct: Keep the last match

```rs
pub fn largest_divisor(n: u32) -> u32 {
    let mut found = 1;
    for d in 1..n {
        if n % d == 0 {
            found = d;
        }
    }
    found
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    while time % b != 0 {
        time += a;
    }
    time
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Going one number too far

```rs
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..=n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}
```

The app should reject it: 4 of 7 tests fail: “Largest divisor can be 1”, “Largest divisor finds the largest”, “Largest divisor is smaller than the number”, “Largest divisor works for every number up to 1000”.

Why it is wrong: `1..=n` ends with `n` itself. Every number is divisible by itself, so the function always returns `n`.

#### Wrong: Going up instead of down

```rs
pub fn largest_divisor(n: u32) -> u32 {
    for d in 1..n {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = a;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}
```

The app should reject it: 2 of 7 tests fail: “Largest divisor finds the largest”, “Largest divisor works for every number up to 1000”.

Why it is wrong: Counting up from 1, the first number that fits is 1.

#### Wrong: Multiplying the two numbers

```rs
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    a * b
}
```

The app should reject it: 3 of 7 tests fail: “Meet again can be the first departure”, “Meet again finds the first time”, “Meet again works for long waits”.

Why it is wrong: After 4 times 6 minutes, both ferries leave together. But that is not the first time: they also do after 12 minutes.

#### Wrong: Beginning at 0

```rs
pub fn largest_divisor(n: u32) -> u32 {
    for d in (1..n).rev() {
        if n % d == 0 {
            return d;
        }
    }
    1
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    let mut time = 0;
    loop {
        if time % b == 0 {
            break time;
        }
        time += a;
    }
}
```

The app should reject it: 3 of 7 tests fail: “Meet again can be the first departure”, “Meet again finds the first time”, “Meet again works for long waits”.

Why it is wrong: 0 is divisible by everything, so the search is over before it begins. The task asks for the next time.

### 16. Tuples

*Lesson*

**`trip` is `("Texel", 12, 2.5)`. How do you get the 12?**

- Correct: `trip.1`. *Indexes start at 0, so the second part has the index 1.*
- Wrong: `trip.2`. *This is the third part, 2.5.*
- Wrong: `trip[1]`. *Square brackets are for arrays. A tuple uses a dot.*
- Wrong: `trip(1)`. *This would call `trip` as a function.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 17. Arrays

*Lesson*

**`depths` is an array with 10 elements. What is the index of the last one?**

- Correct: `depths.len() - 1`, which is 9. *Indexes start at 0, so the last one is one less than the length.*
- Wrong: `depths.len()`, which is 10. *This index is just past the end. Reading it panics.*
- Wrong: `depths[10]`. *This is not an index. It tries to read the element at index 10, which doesn't exist.*

**What is the type of `[1.5, 2.5]`?**

- Correct: `[f64; 2]`. *Two elements of type `f64`. The length is part of the type.*
- Wrong: `(f64, f64)`. *This is a tuple, written with parentheses.*
- Wrong: `[f64]`. *The length is missing.*
- Wrong: `[2; f64]`. *The type of the elements comes first, then the length.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 18. Repair the statistics

*Exercise*

If you change nothing: 8 of 8 tests fail: “Does not round the average”, “Every call starts afresh”, “Looks at the first and the last number”, “Works at the limits”, “Works for the example”, “Works when all are above zero”, “Works when all are below zero”, “Works when all are equal”.

#### Correct: Loop over the values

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

Why it is wrong: `sum / 5` divides one integer by another. The part after the decimal point is gone before `as f64` can save it.

#### Wrong: Going one index too far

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

Why it is wrong: `0..=5` also reads index 5. The last index is 4, so the program panics.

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

### 19. Write a program with arrays and tuples

*Exercise*

If you change nothing: “It does not compile yet”.

#### Correct: The parts from the task

```rs
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
```

The app should accept it: “Correct”.

#### Correct: A function for each question

```rs
const SEATS: i32 = 50;

fn empty_seats(passengers: [i32; 5]) -> [i32; 5] {
    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    empty
}

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        }
    }
    (busy, 5 - busy)
}

fn average(passengers: [i32; 5]) -> f64 {
    let mut sum = 0;
    for number in passengers {
        sum += number;
    }
    sum as f64 / 5.0
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    let (busy, quiet) = busy_and_quiet(passengers);
    println!("Passengers: {passengers:?}");
    println!("Empty seats: {:?}", empty_seats(passengers));
    println!("{busy} busy trips, {quiet} quiet trips");
    println!("Average: {}", average(passengers));
}
```

The app should accept it: “Correct”.

#### Wrong: Dividing first, converting afterwards

```rs
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = (average / 5) as f64;
    println!("Average: {average}");
}
```

The app should reject it: “Expected it to print "Passengers: [31, 18, 44, 27, 12]\nEmpty seats: [19, 32, 6, 23, 38]\n2 busy trips, 3 quiet trips\nAverage: 26.4", but it printed "Passengers: [31, 18, 44, 27, 12]\nEmpty seats: [19, 32, 6, 23, 38]\n2 busy trips, 3 quiet trips\nAverage: 26"”.

Why it is wrong: Two whole numbers give a whole number, so the .4 is gone before the conversion.

#### Wrong: A second array without mut

```rs
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: The array is created with five zeros and then changed, so it has to be `mut`.

#### Wrong: One position too many

```rs
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..=5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
```

The app should reject it: “It compiles, but then it crashes”.

Why it is wrong: The positions of five values are 0 to 4. The compiler cannot see the mistake, but the program panics at position 5.

#### Wrong: Leaving out the limit

```rs
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number > 26 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
```

The app should reject it: “Expected it to print "Passengers: [31, 18, 44, 27, 12]\nEmpty seats: [19, 32, 6, 23, 38]\n2 busy trips, 3 quiet trips\nAverage: 26.4", but it printed "Passengers: [31, 18, 44, 27, 12]\nEmpty seats: [19, 32, 6, 23, 38]\n3 busy trips, 2 quiet trips\nAverage: 26.4"”.

Why it is wrong: This counts trips with more than 26 passengers as busy. The task says 30 or more.

#### Wrong: Printing an array with plain brackets

```rs
const SEATS: i32 = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers}");

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: `println!` does not know how an array should look. `{:?}` prints it the way a programmer would write it.

#### Wrong: A constant without a type

```rs
const SEATS = 50;

fn busy_and_quiet(passengers: [i32; 5]) -> (i32, i32) {
    let mut busy = 0;
    let mut quiet = 0;
    for number in passengers {
        if number >= 30 {
            busy += 1;
        } else {
            quiet += 1;
        }
    }
    (busy, quiet)
}

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    println!("Passengers: {passengers:?}");

    let mut empty = [0; 5];
    for i in 0..5 {
        empty[i] = SEATS - passengers[i];
    }
    println!("Empty seats: {empty:?}");

    let (busy, quiet) = busy_and_quiet(passengers);
    println!("{busy} busy trips, {quiet} quiet trips");

    let mut average = 0;
    for number in passengers {
        average += number;
    }
    let average: f64 = average as f64 / 5.0;
    println!("Average: {average}");
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: For a constant, you always have to write down the type.

### 20. Quiz: Rust syntax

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
   
   - Correct: Only `position`. *It is the only one that is assigned a new value after its `let`.*
   - Wrong: `position` and `step`. *`step` is read in every iteration, but it never changes.*
   - Wrong: All three. *`start` and `step` keep their first value.*
   - Wrong: None. *`position += step` assigns a new value to `position`.*

2. **The compiler says: expected `bool`, found `()`. What do you look for?**
   
   - Correct: A semicolon after the last expression of a function. *With the semicolon, the function returns `()`, which means that there is no value.*
   - Wrong: A missing pair of parentheses. *`()` in this message is a type. It means that there is no value.*
   - Wrong: A condition that is always false. *The compiler checks the type of a condition, not its value.*

3. **`a` is 3 and `b` is 4, both `i32`. Which one gives the exact average?**
   
   - Correct: `(a + b) as f64 / 2.0`. *The sum, 7, is converted before it is divided. The result is 3.5.*
   - Wrong: `((a + b) / 2) as f64`. *Integer division gives 3, and `as f64` can't bring back the remainder.*
   - Wrong: `(a + b) / 2`. *Dividing two integers gives an integer: 3.*
   - Wrong: `(a + b) / 2.0`. *You can't divide an `i32` by an `f64`. This doesn't compile.*

4. **Connect each piece of code to what happens.**
   
   - A `u8` parameter holds 255, and you add 1, in a debug build goes to: It panics while running
   - You use a variable outside of its block goes to: It does not compile
   - You create a variable and never use it goes to: It runs, with a warning
   - `7 / 2` goes to: It runs, and the remainder is dropped
   
   Why: The compiler rejects what it can be sure about. What depends on values that are only known later is checked while the program runs.

5. **How many times does the body of `for i in 2..6` run?**
   
   - Correct: 4 times. *For 2, 3, 4 and 5.*
   - Wrong: 5 times. *That would be `2..=6`.*
   - Wrong: 6 times. *The 6 is where the range ends, not the number of iterations.*
   - Wrong: 3 times. *The start of a range is included.*

6. **Does this compile?**
   
   ```rust
   let count = "3";
   let count = 3;
   ```
   
   - Correct: Yes, there are two variables with the same name. *The second `let` creates a new variable that shadows the first. It may have a different type.*
   - Wrong: No, the type changed. *The type of a variable can't change, but these are two variables.*
   - Wrong: No, `mut` is missing. *`mut` is for assigning a new value to the same variable. Nothing is reassigned here.*

7. **From “Toolchain and Cargo”: you are working on a program and want to see whether it still compiles, as quickly as possible. What do you type?**
   
   - Correct: `cargo check`. *It checks the code, but doesn't produce a program.*
   - Wrong: `cargo run`. *This also produces the program and starts it.*
   - Wrong: `cargo build --release`. *This is the slowest, because the program is also made fast.*

8. **From “Toolchain and Cargo”: what do you know from this part of a message?**
   
   ```
    --> src/main.rs:14:9
   ```
   
   - Correct: The compiler noticed the problem in line 14, column 9. *First the line, then the column. The mistake is there or a little earlier.*
   - Wrong: There are 14 errors, and this is number 9. *The numbers are a place in the file.*
   - Wrong: The problem is in line 9. *The line comes first, and then the column.*

## Stack and heap

### 1. How values are stored

*Lesson*

**How many bytes does an array of the type `[f64; 10]` take?**

- Correct: 80. *Ten elements of 8 bytes each, with nothing in between.*
- Wrong: 10. *That is the number of elements. Each of them takes 8 bytes.*
- Wrong: 88, because the length is stored too. *The length is part of the type. The compiler knows it, so it isn't stored with the array.*
- Wrong: It depends on the numbers. *The size depends only on the type.*

**`a` is an `i32` with the value 1. `b` is an `i32` with the value 2 000 000 000. Which one takes more memory?**

- Correct: Both take the same. *The size depends on the type, and an `i32` always takes 4 bytes.*
- Wrong: `b`, because its value is larger. *A small number takes all 4 bytes too. Most of its bits are 0.*
- Wrong: You can't know before the program runs. *The compiler knows the types, so it knows the sizes too.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. The stack

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 10 of 10, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
18 litres
```

### 3. What the stack can't hold

*Lesson*

**A function calls itself again and again and never returns. What happens?**

- Correct: The program crashes with a stack overflow. *Every call adds a frame, and none is removed, because no call ever returns.*
- Wrong: It runs forever. *Every call needs a new frame, and the stack is small.*
- Wrong: Each call reuses the same frame. *The earlier calls are still waiting, so their frames have to stay.*

**A program asks the user for a number `n`. Which of these can it do?**

- Correct: Create an `i32` with the value `n`. *The value isn't known in advance, but the size is: 4 bytes.*
- Wrong: Create an array with `n` elements. *The length of an array has to be known when the program is compiled.*
- Wrong: Neither of them. *An `i32` always takes 4 bytes, whatever its value is.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. The heap

*Lesson*

**A program reads a list of names from a file. The length of the list is not known in advance. Where are the names stored?**

- Correct: On the heap. *Their size is only known while the program runs.*
- Wrong: On the stack, in an array. *The length of an array has to be known when the program is compiled.*
- Wrong: On the stack, and the frame grows with the list. *The compiler decides the size of a frame, and it never changes.*

**A program has allocated one million bytes on the heap. What does it need on the stack to reach them?**

- Correct: Their address, which takes 8 bytes. *An address always has the same size.*
- Wrong: One million bytes. *These bytes are on the heap. The stack only needs the address.*
- Wrong: Nothing. *Then the program would not know where the memory is.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. String

*Lesson*

**`line` is a mutable `String`, and `name` is a `String`. How do you append `name` to `line`?**

- Correct: `line.push_str(&name);`. *`push_str` appends a whole string, and the `&` turns the `String` into what it needs.*
- Wrong: `line.push_str(name);`. *`push_str` takes a `&str`, and `name` is a `String`. The `&` is missing.*
- Wrong: `line.push(name);`. *`push` appends a single `char`.*
- Wrong: `format!("{line}{name}");`. *This creates a new `String` and leaves `line` as it is.*

**What does `String::from("né").len()` return?**

- Correct: `3`. *`len()` counts bytes. The `n` takes one, and the `é` takes two.*
- Wrong: `2`. *That is the number of characters. `len()` counts bytes.*
- Wrong: `4`. *That would be the number with the quotes, but they aren't part of the string.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Build a String

*Exercise*

If you change nothing: 7 of 7 tests fail: “Bar can be empty or full”, “Bar shows both parts”, “Bar works for every width up to 50”, “Countdown counts down to go”, “Countdown from 0 is only go”, “Countdown works for every number up to 100”, “Countdown works with longer numbers”.

#### Correct: Append to one String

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

#### Correct: Create a new String each time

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

Why it is wrong: `1..from` doesn't include `from`. To include it, write `1..=from`.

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

#### Wrong: One # too many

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

Why it is wrong: The range starts at 0, so the first `filled` characters are those with `i < filled`. With `<=` there is one more.

#### Wrong: Too many -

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

Why it is wrong: The `-` only fill the rest, so there are `width - filled` of them.

### 7. A String in memory

*Lesson*

**`word` was created with `String::from("boat")`. Connect each part to what it tells you.**

- The pointer goes to: Where the bytes are
- The length goes to: How many bytes the string has now
- The capacity goes to: How many bytes fit before a larger buffer is needed

Why: All three are on the stack. Only the bytes of the string are on the heap.

**A `String` contains a book with a million bytes. How many bytes does the variable take on the stack?**

- Correct: 24. *A pointer, a length and a capacity, 8 bytes each. The book is on the heap.*
- Wrong: One million. *The bytes of the string are on the heap.*
- Wrong: 8. *That is the pointer alone. The length and the capacity are there too.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. When a String needs more room

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
tides in!
```

### 9. Vec, a list that can grow

*Lesson*

**You collect the temperatures of a day, and you don't know how many there will be. Which type do you use?**

- Correct: `Vec<f64>`. *It grows as you add elements.*
- Wrong: `[f64; 24]`. *This array always has exactly 24 elements.*
- Wrong: `(f64, f64)`. *This is a tuple of two numbers. Its length is fixed too.*

**A `Vec<i32>` has length 4 and capacity 4. What happens when you `push` a fifth element?**

- Correct: It gets a larger buffer, with all five elements next to each other. *The capacity and the length change. Often the elements have to be copied, and then the pointer changes too.*
- Wrong: The program panics. *That happens if you read at an index that doesn't exist. `push` makes room if necessary.*
- Wrong: The fifth element is stored somewhere else, so the list has two parts. *The elements are always next to each other in a single buffer. That is why all of them may have to be copied.*
- Wrong: The fifth element replaces the last one. *`push` never removes anything.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Build a Vec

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

#### Correct: Change the Vec you were given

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

Why it is wrong: `i` is a `usize`, like `count`, and `of` is an `i32`. You can't multiply them without a conversion.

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

Why it is wrong: `1..count` doesn't include `count`, so the last multiple is missing.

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

Why it is wrong: Then each element is the sum of the numbers *before* that index.

#### Wrong: Only the final sum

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

Why it is wrong: The task asks for the sum at each index, not only at the end.

#### Wrong: Reading the first number without a check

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

Why it is wrong: This panics if the `Vec` is empty, because then there is no index 0.

### 11. Count with a Vec

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Use the deck as an index

```rs
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should accept it: all 5 tests pass.

#### Correct: One variable for each deck

```rs
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut lowest = 0;
    let mut middle = 0;
    let mut top = 0;
    for deck in decks {
        if deck == 0 {
            lowest += 1;
        } else if deck == 1 {
            middle += 1;
        } else {
            top += 1;
        }
    }
    vec![lowest, middle, top]
}
```

The app should accept it: all 5 tests pass.

#### Wrong: One element for each crate

```rs
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; decks.len()];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 4 of 5 tests fail: “Crates per deck counts each deck”, “Crates per deck of nothing is three zeros”, “Crates per deck works for every size”, “Every deck has a place”.

Why it is wrong: There are always three decks. With one crate, this `Vec` has only one element, and with four crates it has one too many.

#### Wrong: Counting in an empty Vec

```rs
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts: Vec<i32> = Vec::new();
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 5 of 5 tests fail: “Crates per deck counts each deck”, “Crates per deck of nothing is three zeros”, “Crates per deck starts afresh each time”, “Crates per deck works for every size”, “Every deck has a place”.

Why it is wrong: An empty `Vec` has no index 0. You can only change an element that exists, so begin with three zeros.

#### Wrong: Setting instead of adding

```rs
pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = 1;
    }
    counts
}
```

The app should reject it: 4 of 5 tests fail: “Crates per deck counts each deck”, “Crates per deck starts afresh each time”, “Crates per deck works for every size”, “Every deck has a place”.

Why it is wrong: With `= 1`, a second crate on the same deck isn't counted.

### 12. Why freeing memory is hard

*Lesson*

**Connect each mistake to its name.**

- Memory is freed, but the program still reads it goes to: Use after free
- Memory is never freed, although the program can't reach it goes to: Memory leak
- Two parts of the program free the same memory goes to: Double free

Why: The memory is freed too early, never, or twice.

**What decides where heap memory is freed in a Rust program?**

- Correct: The compiler, before the program runs. *It works out the right place and adds the code there. Nothing has to search for unused memory while the program runs.*
- Wrong: A garbage collector, while the program runs. *Rust doesn't have one.*
- Wrong: You, with a line of code for each allocation. *You can free memory early, but you never have to.*
- Wrong: Nothing. The memory is only freed when the program ends. *Rust frees it earlier, as soon as it is no longer needed.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Quiz: Stack and heap

*Quiz*

The pass mark is 7 of 8. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **Connect each value to where it is stored. Two of them are in the same place.**
   
   - The number in `let n = 7;` goes to: On the stack
   - The bytes of a `String` goes to: On the heap
   - The length of a `String` goes to: On the stack
   
   Why: Values with a fixed size can be stored in the frame. A `String` or a `Vec` can grow, so its contents are on the heap.

2. **A function has the variable `let floor = 9;`. What happens to it when the function returns?**
   
   - Correct: It is removed together with the frame of the function. *A frame only exists until its function returns.*
   - Wrong: It stays in memory until the program ends. *The frame is removed as soon as the function returns.*
   - Wrong: It moves to the heap. *Rust never moves a variable to the heap by itself.*

3. **`main` calls `sail`, and `sail` calls `steer`. While `steer` is running, how many frames are on the stack?**
   
   - Correct: Three. *`main` and `sail` are waiting, so their frames and variables are still there.*
   - Wrong: One, because only `steer` is running. *The other two have not returned yet, so they still need their variables.*
   - Wrong: Two. *Count `main` as well. It is a function like any other.*

4. **When a full `String` grows, it gets a larger buffer than it needs right now. Why?**
   
   - Correct: So that the next bytes fit without another allocation. *Allocating and copying takes time. With spare capacity, it is rarely necessary.*
   - Wrong: To protect the string from other programs. *Capacity has nothing to do with protection.*
   - Wrong: Because the length has to be an even number. *There is no such rule. The length is the number of bytes in the string.*

5. **What is the difference between `[i32; 3]` and `Vec<i32>`?**
   
   - Correct: The array has a fixed length, and the `Vec` can grow. *The length of the array is part of its type. The `Vec` stores its elements on the heap.*
   - Wrong: The `Vec` can hold values of different types. *All elements of a `Vec` have the same type. Here it is `i32`.*
   - Wrong: The indexes of an array start at 1. *Both start at 0.*
   - Wrong: Only the array stops you from reading past the end. *Both check every index and panic if it is too large.*

6. **A program runs for weeks. It uses more and more memory, although it always does the same thing. Which mistake is likely?**
   
   - Correct: A memory leak. *Memory that is no longer needed is never freed.*
   - Wrong: A double free. *A double free damages the heap. It doesn't make a program use more memory.*
   - Wrong: A stack overflow. *A stack overflow crashes the program at once.*

7. **From “Rust syntax, fast”: what does this print?**
   
   ```rust
   let mut text = String::new();
   for i in 1..4 {
       text.push_str(&format!("{i}"));
   }
   println!("{text}");
   ```
   
   - Correct: `123`. *The end of the range isn't included, so the loop runs for 1, 2 and 3.*
   - Wrong: `1234`. *For that, the range would have to be `1..=4`.*
   - Wrong: `6`. *`format!` creates strings. They are appended, not added up.*

8. **From “Rust syntax, fast”: why does this function not compile?**
   
   ```rust
   fn shout(text: String) -> String {
       format!("{text}!");
   }
   ```
   
   - Correct: The semicolon throws the function's value away. *Without the semicolon, the new `String` is the value that the function returns.*
   - Wrong: `text` is not marked `mut`. *The function doesn't change `text`. It only reads it.*
   - Wrong: `format!` prints and returns nothing. *`println!` prints. `format!` returns a `String`.*

## Ownership

### 1. Ownership and moves

*Lesson*

**After `let b = a;`, when is the string freed?**

- Correct: When `b` goes out of scope. *`b` is the owner now, so only its scope matters.*
- Wrong: When `a` goes out of scope. *`a` created the string, but it is no longer the owner.*
- Wrong: Twice, once for each variable. *That would be a double free, and the rule prevents it.*
- Wrong: Never. *Every value has an owner, and it is freed when that owner goes out of scope.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. A move in memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
hi there, 3
```

### 3. Passing a String to a function

*Predict*

**What happens when you try to run this?**

- Correct: It does not compile. *`greet(user)` moves the string into `greet`. After that, `user` can't be used, so the compiler rejects the last line.*
- Wrong: It prints both lines. *That would happen in a language where both names refer to the same object. Here, the string was moved out of `user`.*
- Wrong: It prints the first line, then crashes. *The compiler finds this mistake, so the program never starts.*
- Wrong: It prints both lines, but the second name is empty. *A moved variable isn't an empty string. The compiler doesn't let you read it at all.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the compiler's error, E0382.

### 4. Copy and clone

*Lesson*

**After which of these can you still use `x`?**

- Correct: `let x = 7; let y = x;`. *An integer is `Copy`, so `x` keeps its value.*
- Correct: `let x = true; let y = x;`. *`bool` is `Copy` too.*
- Correct: `let x = String::from("a"); let y = x.clone();`. *`y` gets a string of its own, and `x` keeps the original.*
- Wrong: `let x = String::from("a"); let y = x;`. *A `String` is moved. `y` is the owner now.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. Moving a Vec

*Lesson*

**`depths` is a `Vec<i32>`. After which of these can you still use `depths`?**

- Correct: `for i in 0..depths.len()`, with `depths[i]` inside. *This loops over a range and only reads the `Vec`.*
- Correct: `for depth in depths.clone()`. *The loop takes ownership of the copy. But copying takes time and memory, and *Borrowing* shows how to do without it.*
- Wrong: `for depth in depths`. *The `Vec` is moved into the loop.*
- Wrong: `let list = depths;` and then `for depth in list`. *The `Vec` was already moved from `depths` to `list`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Copy or move?

*Predict*

**What happens when you try to run this?**

- Correct: It prints `Total: 20 becomes 40`. *`price` is an integer, so `double` gets a copy. `label` is moved, but it isn't used afterwards.*
- Wrong: It does not compile, because `price` was passed to `double`. *An integer is `Copy`. `double` gets a copy, and `price` can still be used.*
- Wrong: It does not compile, because `label` was moved to `title`. *A move alone is not an error. Only *using* `label` after the move would be one.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
Total: 20 becomes 40
```

### 7. Fix a use after a move

*Exercise*

If you change nothing: it does not compile, with error E0382.

#### Correct: Clone the name

```rs
pub fn receipt(customer: String) -> String {
    let top = banner(customer.clone());
    format!("{top}\nPaid by {customer}")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
```

The app should accept it: all 7 tests pass.

#### Correct: Use the name before you move it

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

The app should accept it: all 7 tests pass.

#### Wrong: The result for Ada as a string literal

```rs
pub fn receipt(_customer: String) -> String {
    String::from("*** Ada ***\nPaid by Ada")
}
```

The app should reject it: 6 of 7 tests fail: “Every receipt stands alone”, “Keeps every name as it is”, “Keeps every sign in a name”, “Works for another name”, “Works for long names”, “Works for short names”.

Why it is wrong: This is only right for one name. The tests use other names too.

#### Wrong: Leaving the name out of the second line

```rs
pub fn receipt(customer: String) -> String {
    let top = banner(customer);
    format!("{top}\nPaid by")
}

fn banner(name: String) -> String {
    format!("*** {name} ***")
}
```

The app should reject it: 7 of 7 tests fail: “Every receipt stands alone”, “Keeps every name as it is”, “Keeps every sign in a name”, “Works for another name”, “Works for long names”, “Works for short names”, “Works for the example”.

Why it is wrong: This compiles, because the name isn't needed after the move. But the receipt doesn't say who paid.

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

Why it is wrong: With `&`, the call no longer passes a `String`, but the signature of `banner` still asks for one. Both have to match.

#### Question after finishing

**Suppose you use `banner(customer.clone())`. What does the `clone` cost?**

- Correct: A new allocation on the heap, with a copy of the name. *`clone` allocates memory and copies all the bytes. For a short name, this hardly matters.*
- Wrong: Nothing, because only the part on the stack is copied. *That describes a move. `clone` copies the bytes on the heap too.*
- Wrong: The original name can no longer be used. *The original stays as it was, and `customer` still owns it.*

### 8. Moving into a function and back

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
ahoy!
```

### 9. Take and return a String

*Exercise*

If you change nothing: 10 of 10 tests fail: “Adds the name on a new line”, “Always adds a new line”, “Every letter stands alone”, “Hands back the same letter”, “Hands back the same letter for long texts”, “Keeps the name as it is”, “Keeps the rest of the letter”, “Works for long letters”, “Works for long names”, “Works for short texts”.

#### Correct: Make the parameter mutable

```rs
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter
}
```

The app should accept it: all 10 tests pass.

#### Correct: Move it into a mutable variable

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}
```

The app should accept it: all 10 tests pass.

#### Wrong: A new String with format!

```rs
pub fn sign(letter: String, name: String) -> String {
    format!("{letter}\n{name}")
}
```

The app should reject it: 2 of 10 tests fail: “Hands back the same letter”, “Hands back the same letter for long texts”.

Why it is wrong: The result looks right, but it is a new `String`, and the original letter is freed. The task asks for the same one.

#### Wrong: Changing a clone

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter.clone();
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}
```

The app should reject it: 2 of 10 tests fail: “Hands back the same letter”, “Hands back the same letter for long texts”.

Why it is wrong: This signs a copy. The letter that was passed in is freed.

#### Wrong: Forgetting the newline

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str(&name);
    signed
}
```

The app should reject it: 8 of 10 tests fail: “Adds the name on a new line”, “Always adds a new line”, “Every letter stands alone”, “Keeps the name as it is”, “Keeps the rest of the letter”, “Works for long letters”, “Works for long names”, “Works for short texts”.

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

Why it is wrong: With the semicolon, the function returns `()` instead of the letter.

#### Wrong: Forgetting mut

```rs
pub fn sign(letter: String, name: String) -> String {
    letter.push_str("\n");
    letter.push_str(&name);
    letter
}
```

The app should reject it: it does not compile, with error E0596.

Why it is wrong: Without `mut`, the variable can't be changed.

### 10. Scope and drop

*Lesson*

**What does `drop(x)` do if `x` is a `String`?**

- Correct: It takes ownership of `x`, and the string is freed when `drop` returns. *It is an ordinary move into a function that returns nothing.*
- Wrong: It marks `x`, so that the string is freed later. *The string is freed before the next line runs.*
- Wrong: It empties the string, and `x` can still be used. *The string is moved into `drop`. Using `x` afterwards is error E0382.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 11. The order of dropping

*Predict*

**In which order are the three values freed?**

- Correct: b, then c, then a. *`b` was moved into `keep`, so it is freed when `keep` returns. The variables of `main` follow at the end, the newest first.*
- Wrong: a, then b, then c. *`b` was moved into `keep` and is freed there. And the variables of a function are freed in reverse order.*
- Wrong: c, then b, then a. *That would be right if `main` still owned `b`. But it was moved into `keep`.*
- Wrong: b, then a, then c. *`b` does come first. But the other two are freed in reverse order, so `c` comes before `a`.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
keeping b
freeing b
still here: a and c
freeing c
freeing a
```

### 12. Free values at the right moment

*Exercise*

If you change nothing: “Expected it to print "on board: lamp, flag, rope and sail\nfreeing rope\nit is noon\nfreeing sail\nthe day ends\nfreeing flag\nfreeing lamp", but it printed "on board: lamp, flag, rope and sail\nit is noon\nthe day ends\nfreeing sail\nfreeing rope\nfreeing flag\nfreeing lamp"”.

#### Correct: drop for the rope, a block for the sail

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    {
        let sail = Noisy { name: String::from("sail") };
        println!(
            "on board: {}, {}, {} and {}",
            lamp.name, flag.name, rope.name, sail.name
        );
        drop(rope);
        println!("it is noon");
    }
    println!("the day ends");
}
```

The app should accept it: “Correct”.

#### Correct: drop for both

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    drop(rope);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}
```

The app should accept it: “Correct”.

#### Wrong: Freeing both at the same moment

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    drop(rope);
    drop(sail);
    println!("it is noon");
    println!("the day ends");
}
```

The app should reject it: “Expected it to print "on board: lamp, flag, rope and sail\nfreeing rope\nit is noon\nfreeing sail\nthe day ends\nfreeing flag\nfreeing lamp", but it printed "on board: lamp, flag, rope and sail\nfreeing rope\nfreeing sail\nit is noon\nthe day ends\nfreeing flag\nfreeing lamp"”.

Why it is wrong: The sail is still needed until noon, but here it is freed together with the rope.

#### Wrong: Freeing the rope before it is used

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    drop(rope);
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    println!("it is noon");
    drop(sail);
    println!("the day ends");
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: `drop` takes ownership of the rope, so its name can't be printed afterwards.

#### Wrong: Printing the lines yourself

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    println!("freeing rope");
    println!("it is noon");
    println!("freeing sail");
    println!("the day ends");
}
```

The app should reject it: “Expected it to print "on board: lamp, flag, rope and sail\nfreeing rope\nit is noon\nfreeing sail\nthe day ends\nfreeing flag\nfreeing lamp", but it printed "on board: lamp, flag, rope and sail\nfreeing rope\nit is noon\nfreeing sail\nthe day ends\nfreeing sail\nfreeing rope\nfreeing flag\nfreeing lamp"”.

Why it is wrong: The lines appear in the right place, but the values are still freed at the end. So `freeing rope` and `freeing sail` appear twice.

#### Wrong: Using the sail outside of its block

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    {
        let sail = Noisy { name: String::from("sail") };
        println!("it is noon");
    }
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    drop(rope);
    println!("the day ends");
}
```

The app should reject it: “It does not compile yet”.

Why it is wrong: `sail` is only in scope inside the inner block. After the block, the compiler doesn't know the name.

#### Wrong: Freeing the lamp before the flag

```rs
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("freeing {}", self.name);
    }
}

fn main() {
    let lamp = Noisy { name: String::from("lamp") };
    let flag = Noisy { name: String::from("flag") };
    let rope = Noisy { name: String::from("rope") };
    let sail = Noisy { name: String::from("sail") };
    println!(
        "on board: {}, {}, {} and {}",
        lamp.name, flag.name, rope.name, sail.name
    );
    drop(rope);
    println!("it is noon");
    drop(sail);
    println!("the day ends");
    drop(lamp);
    drop(flag);
}
```

The app should reject it: “Expected it to print "on board: lamp, flag, rope and sail\nfreeing rope\nit is noon\nfreeing sail\nthe day ends\nfreeing flag\nfreeing lamp", but it printed "on board: lamp, flag, rope and sail\nfreeing rope\nit is noon\nfreeing sail\nthe day ends\nfreeing lamp\nfreeing flag"”.

Why it is wrong: The newest variable is freed first, so the flag would be freed before the lamp without your help. Here, `drop` is called in the wrong order.

### 13. Cause a move error on purpose

*Exercise*

If you change nothing: “It should be refused by the compiler, but it ran”.

#### Correct: Print the moved variable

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

#### Wrong: Printing holder twice

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {holder}");
}
```

The app should reject it: “It should be refused by the compiler, but it ran”.

Why it is wrong: Printing only reads `holder`, so it is still the owner, and the program still compiles.

#### Wrong: A misspelled name

```rs
fn main() {
    let ticket = String::from("A7");
    let holder = ticket;
    println!("{holder} {tiket}");
}
```

The app should reject it: “Expected error E0382, but the compiler reported E0425”.

Why it is wrong: This is a different error, E0425: the compiler doesn't know the name `tiket`.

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

Why it is wrong: There is an E0382, but calling `push` on a variable without `mut` adds an E0596.

### 14. Quiz: Ownership

*Quiz*

The pass mark is 5 of 6. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **`a` is a `String`. What does `let b = a;` copy?**
   
   - Correct: Only the pointer, the length and the capacity. *These three are on the stack. The bytes on the heap are not copied.*
   - Wrong: The bytes on the heap. *`clone` does that.*
   - Wrong: Everything, on the stack and on the heap. *A move never copies heap memory, however large it is.*

2. **`a` is a `String`. Look at each of these lines on its own, and connect it to what it does.**
   
   - `let b = a;` goes to: Makes `b` the owner of the same string
   - `let b = a.clone();` goes to: Creates a second string
   - `drop(a);` goes to: Frees the string now
   - `println!("{a}");` goes to: Only reads the string
   
   Why: After `let b = a;` and `drop(a);`, you can't use `a` any more. After the other two, `a` is still the owner.

3. **`main` calls `show(text)`, and `text` is a `String`. When is it freed?**
   
   ```rust
   fn show(text: String) {
       println!("{text}");
   }
   ```
   
   - Correct: When `show` returns. *The parameter is the owner, and it goes out of scope there.*
   - Wrong: When `main` returns. *The string was moved into `show`, so the scope in `main` no longer matters.*
   - Wrong: Only if `show` calls `drop`. *That isn't necessary. A value is always freed when its owner goes out of scope.*

4. **`x` has one of these types. For which of them can you still use `x` after `let y = x;`?**
   
   - Correct: `i32`. *Integers are `Copy`.*
   - Correct: `bool`. *`bool` is `Copy`.*
   - Wrong: `String`. *It owns heap memory, so it is moved.*
   - Wrong: `Vec<i32>`. *It owns heap memory, so it is moved, although each of its elements is `Copy`.*

5. **This function compiles. Why does it return `text` as well?**
   
   ```rust
   fn measure(text: String) -> (String, usize) {
       let length = text.len();
       (text, length)
   }
   ```
   
   - Correct: So that the caller can use the string again. *Calling `measure` moves the string in, and returning it moves it out again.*
   - Wrong: Because the string would never be freed otherwise. *It would be freed when `measure` returns, and the caller could no longer use it.*
   - Wrong: Because a function has to return everything it takes. *There is no such rule, and most functions don't.*

6. **The compiler says `borrow of moved value: token`. What do you look for first?**
   
   - Correct: The place where `token` was moved. *The compiler marks it with “value moved here”. You have to change that line, or the one that uses `token` afterwards.*
   - Wrong: A place where `token` was never given a value. *That is a different error, about a variable that may not have a value yet.*
   - Wrong: A missing `mut`. *`mut` allows you to change a value. It has nothing to do with ownership.*

### 15. Run a cloakroom

*Project*

Press **Start project** first. If you change nothing and check milestone 1: 10 of 10 tests fail: “A new coat goes to the end”, “An empty room gets its first coat”, “Every room stands alone”, “It is the coat itself and not a copy”, “The other coats are still the same ones”, “Two equal coats are both kept”, “Works for a full room and any coat”, “Works for huge rooms”, “Works for short and long texts”, “Works for small rooms”.

#### Correct, all milestones: Mutable parameters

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

Check milestone 3 and the app should accept it: all 30 tests pass.

#### Correct, all milestones: Mutable variables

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

Check milestone 3 and the app should accept it: all 30 tests pass.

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

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “The other coats are still the same ones”.

Why it is wrong: The new coat is the original, but all the others were replaced by copies.

#### Wrong, milestone 1: Adding a copy of the coat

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

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “It is the coat itself and not a copy”.

Why it is wrong: The room gets a copy, and the original coat is freed.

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

Check milestone 1 and the app should reject it: 6 of 10 tests fail: “A new coat goes to the end”, “It is the coat itself and not a copy”, “The other coats are still the same ones”, “Works for a full room and any coat”, “Works for huge rooms”, “Works for small rooms”.

Why it is wrong: The task says that the coat is appended. The order decides which number a coat has.

#### Wrong, milestone 2: Mixing up the originals and the copies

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

Check milestone 2 and the app should reject it: 1 of 18 tests fails: “The room keeps the original coats”.

Why it is wrong: The office gets the original coats, and the room is left with copies. The two lists look the same, but only one of them has the originals.

#### Wrong, milestone 2: Returning the same Vec twice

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

Why it is wrong: The first `room` in the tuple moves it, so the second one can't use it any more.

#### Wrong, milestone 2: Giving the office an empty Vec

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

Check milestone 2 and the app should reject it: 6 of 18 tests fail: “Both lists name every coat”, “Every list stands alone”, “Works for a full room with equal coats”, “Works for huge rooms”, “Works for short and long texts”, “Works for small rooms”.

Why it is wrong: This compiles, but the list of the office contains no coats.

#### Wrong, milestone 3: Using the index instead of remove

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

Why it is wrong: `room[number]` only gives you access to the coat. You can't move an element out of a `Vec` like that, because it would leave a gap.

#### Wrong, milestone 3: Returning a copy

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

Check milestone 3 and the app should reject it: 11 of 30 tests fail: “Every room stands alone”, “It is the coat itself and not a copy”, “The coat is no longer in the room”, “The last coat leaves an empty room”, “The other coats are still the same ones”, “The others keep their order”, “Works for a full room with equal coats”, “Works for a huge room”, “Works for every number in a larger room”, “Works for every number in a small room”, “Works for short and long texts”.

Why it is wrong: The caller gets a copy, and the original coat is still in the room.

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

Check milestone 3 and the app should reject it: 7 of 30 tests fail: “Every room stands alone”, “The other coats are still the same ones”, “The others keep their order”, “Works for a full room with equal coats”, “Works for a huge room”, “Works for every number in a larger room”, “Works for every number in a small room”.

Why it is wrong: `swap_remove` fills the gap with the last coat. It is faster, but it can change the order.

#### Running the finished program

With a correct answer in place, press **Run**. It should show:

```text
In the room: ["red scarf", "black coat", "grey hat"]
Handed back: black coat
Still in the room: ["red scarf", "grey hat"]
The office list still says: ["red scarf", "black coat", "grey hat"]
```

## Borrowing

### 1. Shared references

*Lesson*

**`word` is a `String`. After which of these lines can you still use `word`?**

- Correct: `let n = measure(&word);`, where `measure` takes a `&String`. *The string was only borrowed, and only until the call returned.*
- Correct: `let r = &word;`. *`r` is a reference. `word` is still the owner, and you can read both.*
- Wrong: `let other = word;`. *This is a move. `other` is the owner now.*
- Wrong: `keep(word);`, where `keep` takes a `String`. *Without the `&`, the string is moved into the function.*

**`main` calls `measure(&word)`. What happens to the string when `measure` returns?**

- Correct: Nothing. `word` still owns it. *The reference is gone, but it was never the owner. The string is freed when `word` goes out of scope.*
- Wrong: It is freed, because `text` goes out of scope. *`text` is only a reference. A value is freed when its owner goes out of scope.*
- Wrong: It is moved back into `word`. *It was never moved out of `word`.*
- Wrong: A copy of it is freed. *No copy was made. The function read the original.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. A shared reference in memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
hey: 3 bytes
```

### 3. Looping over a borrowed Vec

*Lesson*

**A function has the parameter `names: &Vec<String>`. Which loop goes through all the names?**

- Correct: `for name in names`. *`names` is already a reference, so the loop only borrows the `Vec`.*
- Wrong: `for name in &names`. *This is a reference to a reference, and a loop can't go through that.*
- Wrong: `for name in names.len()`. *`len()` returns a single number, and a loop needs a range or a collection.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. Read without taking ownership

*Exercise*

If you change nothing: 13 of 13 tests fail: “Asking again gives the same answer”, “Count longer leaves out the limit itself”, “Count longer of nothing is 0”, “Count longer works for every limit”, “Count longer works for every size”, “Lengths are counted in bytes”, “Same length compares two lengths”, “Same length works for every length”, “Spaces and other signs count too”, “Spare room does not count”, “Total length adds up all words”, “Total length of nothing is 0”, “Total length works for every size”.

#### Correct: Loop over the elements

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}
```

The app should accept it: all 13 tests pass.

#### Correct: Loop over the indexes

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for i in 0..words.len() {
        total += words[i].len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for i in 0..words.len() {
        if words[i].len() > limit {
            count += 1;
        }
    }
    count
}
```

The app should accept it: all 13 tests pass.

#### Wrong: Comparing the strings themselves

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a == b
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}
```

The app should reject it: 5 of 13 tests fail: “Lengths are counted in bytes”, “Same length compares two lengths”, “Same length works for every length”, “Spaces and other signs count too”, “Spare room does not count”.

Why it is wrong: `a == b` compares the contents. `boat` and `tide` are different strings, but they have the same length.

#### Wrong: Moving the Vec out of the reference

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in *words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `*words` is the `Vec` itself, and the loop would move it. But the function only borrowed it, so it can't move it.

#### Wrong: A reference to a reference

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in &words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}
```

The app should reject it: it does not compile, with error E0277.

Why it is wrong: `words` is already a reference. `&words` is a reference to that reference, and a loop can't go through it.

#### Wrong: Counting the limit itself

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() >= limit {
            count += 1;
        }
    }
    count
}
```

The app should reject it: 7 of 13 tests fail: “Asking again gives the same answer”, “Count longer leaves out the limit itself”, “Count longer of nothing is 0”, “Count longer works for every limit”, “Lengths are counted in bytes”, “Spaces and other signs count too”, “Spare room does not count”.

Why it is wrong: With `>=`, a string with exactly `limit` bytes is counted too.

#### Wrong: Counting characters

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.chars().count() == b.chars().count()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total += word.chars().count();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.chars().count() > limit {
            count += 1;
        }
    }
    count
}
```

The app should reject it: 1 of 13 tests fails: “Lengths are counted in bytes”.

Why it is wrong: `é` is one character, but it takes two bytes. The task asks for the length that `len()` returns.

#### Wrong: Keeping only the last length

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    let mut total = 0;
    for word in words {
        total = word.len();
    }
    total
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() > limit {
            count += 1;
        }
    }
    count
}
```

The app should reject it: 6 of 13 tests fail: “Asking again gives the same answer”, “Lengths are counted in bytes”, “Spaces and other signs count too”, “Spare room does not count”, “Total length adds up all words”, “Total length works for every size”.

Why it is wrong: `=` replaces the sum. To add to it, write `+=`.

### 5. Find the longest String

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Keep a reference

```rs
pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}
```

The app should accept it: all 9 tests pass.

#### Correct: Keep an index

```rs
pub fn longest(words: &Vec<String>) -> String {
    let mut position = 0;
    for i in 0..words.len() {
        if words[i].len() > words[position].len() {
            position = i;
        }
    }
    words[position].clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for i in 0..words.len() {
        text = format!("{text}{} ", words[i]);
    }
    let found = longest(&words);
    format!("{text}(longest: {found})")
}
```

The app should accept it: all 9 tests pass.

#### Wrong: Taking the last of the longest

```rs
pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() >= found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}
```

The app should reject it: 3 of 9 tests fail: “Longest gives the first of several”, “Report leaves the texts as they are”, “Report names all texts and the longest”.

Why it is wrong: With `>=`, a later string of the same length replaces the earlier one. The task asks for the first one.

#### Wrong: Moving the Vec before the call of longest

```rs
pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in words {
        text.push_str(&word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}
```

The app should reject it: it does not compile, with error E0382.

Why it is wrong: In `report`, `words` is the `Vec` itself, so `for word in words` moves it. `for word in &words` only borrows it.

#### Wrong: Passing the Vec instead of a reference

```rs
pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found.clone()
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(words))
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `longest` takes a reference, so the call needs an `&`: `longest(&words)`.

#### Wrong: Returning the reference

```rs
pub fn longest(words: &Vec<String>) -> String {
    let mut found = &words[0];
    for word in words {
        if word.len() > found.len() {
            found = word;
        }
    }
    found
}

pub fn report(words: Vec<String>) -> String {
    let mut text = String::new();
    for word in &words {
        text.push_str(word);
        text.push_str(" ");
    }
    format!("{text}(longest: {})", longest(&words))
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `found` is a reference to a string in the `Vec` of the caller, but the function returns a `String`. So it needs a clone.

### 6. Mutable references

*Lesson*

**`text` is a `String`. Connect each function to what happens if you pass `text` to it.**

- `fn a(text: String)` goes to: It takes ownership, so you can't use the string any more
- `fn b(text: &String)` goes to: It can only read the string
- `fn c(text: &mut String)` goes to: It may change the string, and you can still use it

Why: The signature tells you what the function can do. You don't have to read its body.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 7. Dereferencing

*Lesson*

**`fn reset(count: &mut i32)` should set the caller's integer to 0. What belongs in the body?**

- Correct: `*count = 0;`. *This assigns to the integer that `count` points to.*
- Wrong: `count = 0;`. *`count` is a reference, and 0 is an integer. The types don't match, so this doesn't compile.*
- Wrong: `let count = 0;`. *This creates a new variable with the same name. It compiles, but the caller's integer doesn't change.*
- Wrong: `&mut count = 0;`. *`&mut` creates a reference. To follow one, you need the `*`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Changing values in place

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (swap_exchanges_two_numbers, swap_works_for_any_two_numbers, E0432).

#### Correct: Dereference each reference

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}
```

The app should accept it: all 4 tests pass.

#### Correct: Copy first, then assign

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
}
```

The app should accept it: all 4 tests pass.

#### Wrong: Overwriting the first number too early

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
    *b = *a;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}
```

The app should reject it: 2 of 4 tests fail: “Swap exchanges two numbers”, “Swap works for any two numbers”.

Why it is wrong: After `*a = *b;` both numbers are the same, and the old value of `*a` is lost.

#### Wrong: Swapping two copies

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let mut first = *a;
    let mut second = *b;
    let old = first;
    first = second;
    second = old;
    println!("{first} {second}");
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
}
```

The app should reject it: 2 of 4 tests fail: “Swap exchanges two numbers”, “Swap works for any two numbers”.

Why it is wrong: `let mut first = *a;` copies the number. The copies are exchanged, but the caller's numbers don't change.

#### Wrong: Setting the first tank to 0 too early

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *from = 0;
    *to += *from;
}
```

The app should reject it: 2 of 4 tests fail: “Pour moves everything”, “Pour works for all amounts”.

Why it is wrong: After `*from = 0;` there is nothing left to pour. Add first, or copy the number into a variable.

### 9. Changing every element

*Lesson*

**`depths` is a mutable `Vec<i32>`. Which loop adds 1 to every element?**

- Correct: `for depth in &mut depths { *depth += 1; }`. *Each `depth` is a mutable reference to an element of the `Vec`.*
- Correct: `for i in 0..depths.len() { depths[i] += 1; }`. *`depths[i]` is the element itself, so this needs no `*`.*
- Wrong: `for depth in &depths { *depth += 1; }`. *These are shared references, so the elements can only be read. This doesn't compile.*
- Wrong: `for depth in &mut depths { depth += 1; }`. *`depth` is a reference. The `*` is missing, so this doesn't compile.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Changing a Vec in place

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (limit_all_lowers_what_is_too_high, limit_all_works_for_every_limit, limit_all_works_for_every_size, raise_all_changes_the_list_itself, raise_all_works_for_every_amount, raise_all_works_for_every_size, E0432).

#### Correct: Loop over mutable references

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should accept it: all 9 tests pass.

#### Correct: Loop over the indexes

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for i in 0..depths.len() {
        depths[i] += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for i in 0..depths.len() {
        if depths[i] > highest {
            depths[i] = highest;
        }
    }
}

pub fn corrected(depths: Vec<i32>) -> Vec<i32> {
    let mut mine = depths;
    for i in 0..mine.len() {
        mine[i] *= 2;
    }
    raise_all(&mut mine, 3);
    limit_all(&mut mine, 100);
    mine
}
```

The app should accept it: all 9 tests pass.

#### Wrong: Forgetting to dereference

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: it does not compile, with error E0368.

Why it is wrong: `depth` is a reference, and you can't add a number to a reference. `*depth` is the number.

#### Wrong: Looping over shared references

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in &*depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: it does not compile, with error E0594.

Why it is wrong: `&*depths` is a shared reference, so each `depth` is a shared reference too. You can't change anything through it.

#### Wrong: Raising a clone

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    let mut raised = depths.clone();
    for depth in &mut raised {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: 6 of 9 tests fail: “Corrected does the steps in order”, “Corrected works for every number”, “Corrected works for every size”, “Raise all changes the list itself”, “Raise all works for every amount”, “Raise all works for every size”.

Why it is wrong: The clone has the right numbers, but it is freed when the function returns. The caller's `Vec` hasn't changed.

#### Wrong: Comparing the wrong way round

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth < highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: 6 of 9 tests fail: “Corrected does the steps in order”, “Corrected works for every number”, “Corrected works for every size”, “Limit all lowers what is too high”, “Limit all works for every limit”, “Limit all works for every size”.

Why it is wrong: This raises the low numbers instead of lowering the high ones.

#### Wrong: Stopping at the first number

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
            return;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: 4 of 9 tests fail: “Corrected works for every size”, “Limit all lowers what is too high”, “Limit all works for every limit”, “Limit all works for every size”.

Why it is wrong: `return` ends the whole function, so the numbers after it are never checked.

#### Wrong: A shared reference in corrected

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &depths {
        *depth *= 2;
    }
    raise_all(&mut depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: it does not compile, with error E0594.

Why it is wrong: `&depths` gives you shared references. To change the numbers, the loop needs `&mut depths`.

#### Wrong: Passing the Vec instead of a reference

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    raise_all(depths, 3);
    limit_all(&mut depths, 100);
    depths
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `raise_all` takes a mutable reference. The call has to create one with `&mut`.

#### Wrong: Limiting before raising

```rs
pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        if *depth > highest {
            *depth = highest;
        }
    }
}

pub fn corrected(mut depths: Vec<i32>) -> Vec<i32> {
    for depth in &mut depths {
        *depth *= 2;
    }
    limit_all(&mut depths, 100);
    raise_all(&mut depths, 3);
    depths
}
```

The app should reject it: 3 of 9 tests fail: “Corrected does the steps in order”, “Corrected works for every number”, “Corrected works for every size”.

Why it is wrong: 60 is doubled, limited to 100, and then raised to 103. The limit has to come last.

### 11. Shared or mutable, never both

*Lesson*

**A `Vec` has 2 elements and a capacity of 10. `first` is a reference to the first element and is still needed. Can you call `push`?**

- Correct: No, because the `Vec` is still borrowed. *`push` needs a mutable reference, and `first` is a shared one. The compiler only checks that. It doesn't know the capacity, because that depends on the running program.*
- Wrong: Yes, because the elements don't have to be copied. *That may be true while the program runs. But the compiler decides earlier, and it only checks the borrows.*
- Wrong: Yes, because `push` only changes the end of the `Vec`. *`push` borrows the whole `Vec` mutably, and it may have to copy all the elements.*
- Wrong: No, because the new element could overwrite the first one. *`push` never overwrites an element. The compiler rejects it for another reason.*

**`list` is a `Vec<i32>`. Which of these can exist at the same time, if all of them are still needed?**

- Correct: Three shared references to `list`. *Any number of shared references is allowed.*
- Correct: One mutable reference to `list`, and nothing else. *One mutable reference is allowed if there is no other one.*
- Wrong: One mutable and one shared reference to `list`. *The value could change while it is being read.*
- Wrong: Two mutable references to `list`. *There can only be one mutable reference at a time.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 12. Using a borrowed variable

*Lesson*

**`r` is a mutable reference to `list`, and it is needed again further down. What can you do with `list` until then?**

- Correct: Nothing. *While there is a mutable reference, you can only use the value through that reference.*
- Wrong: Read it, but not change it. *That is true for a shared reference. With a mutable reference, you can't read `list` either.*
- Wrong: Read and change it, because it is the owner. *The owner has to follow the rule too.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Where a borrow ends

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 9 of 9, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
4 and 7
[4, 7, 8]
```

### 14. Do these borrows overlap?

*Predict*

**What happens when you try to run this?**

- Correct: It does not compile, because of `next`. *`next` is a reference to an element, and the last line still needs it. So the `Vec` is still borrowed when `push` wants to change it.*
- Wrong: It does not compile, because of `count`. *`count` is an integer. `len()` borrows the `Vec` only until it returns, and its result has no connection to the `Vec`.*
- Wrong: It prints `21 of 2`. *`count` would be 2. But `next` still borrows the `Vec` when `push` is called, so the program doesn't compile.*
- Wrong: It prints `21 of 3`. *`count` was set before 23 was added, so it would be 2. But the program doesn't compile anyway.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the compiler's error, E0502.

### 15. The same program in another order

*Predict*

**What happens now?**

- Correct: It prints `21 of 3`. *The `Vec` is changed before it is borrowed, and 23 has already been added when `len()` is called.*
- Wrong: It prints `21 of 2`. *It does compile now. But is `len()` called before or after 23 is added?*
- Wrong: It does not compile, because the `Vec` changes while `next` borrows it. *`next` is created after the `push`. When the `Vec` changes, it isn't borrowed yet.*
- Wrong: It does not compile, because `len()` reads the `Vec` while `next` still borrows it. *Both only read, and any number of shared references is allowed.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
21 of 3
```

### 16. An overlap, line by line

*Trace*

The compiler refuses this program with E0502. Press **Show the compiler's message** to see that. Step to the end with **Next** or **Play**. The unit is finished at step 5 of 5, not before. Then press **Back**: each step should look the same as on the way forward.

### 17. Repair the overlap

*Exercise*

If you change nothing: it does not compile, with error E0502.

#### Correct: Copy the number

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}
```

The app should accept it: all 5 tests pass.

#### Correct: Finish reading first

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    let ahead = *leader - start;
    scores.push(start);
    ahead
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Using a mutable reference

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &mut scores[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}
```

The app should reject it: it does not compile, with error E0499.

Why it is wrong: Now `leader` is a mutable reference, and `push` needs another one. The first borrow still lasts beyond the `push`.

#### Wrong: Leaving out the push

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    *leader - start
}
```

The app should reject it: 4 of 5 tests fail: “Several players can join”, “The new player goes to the end”, “Works for every leader”, “Works for every number of players”.

Why it is wrong: This compiles, because nothing changes the `Vec` any more. But the new player is missing.

#### Wrong: Adding the player to a clone

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    let mut longer = scores.clone();
    longer.push(start);
    *leader - start
}
```

The app should reject it: 4 of 5 tests fail: “Several players can join”, “The new player goes to the end”, “Works for every leader”, “Works for every number of players”.

Why it is wrong: The new player is added to the clone, which is freed at the end. The caller's `Vec` hasn't changed.

#### Wrong: Returning the new player's points

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    start
}
```

The app should reject it: 3 of 5 tests fail: “It says how far ahead the leader is”, “Several players can join”, “Works for every leader”.

Why it is wrong: The function should return how far ahead the leader is. For a leader with 41 points, these are two different numbers.

#### Wrong: Using the last element

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    scores[scores.len() - 1] - start
}
```

The app should reject it: 4 of 5 tests fail: “It says how far ahead the leader is”, “Several players can join”, “Works for every leader”, “Works for every number of players”.

Why it is wrong: After the `push`, the last element is the new player's own score.

#### Question after finishing

**One way to repair this is `let leader = scores[0];`, without the `&` and the two `*`. Why does that help?**

- Correct: `leader` is a copy, so nothing is borrowed. *An `i32` is `Copy`. After this line, `leader` has no connection to the `Vec`.*
- Wrong: `leader` now owns the first element of the `Vec`. *The `Vec` still owns all its elements. `leader` has a copy.*
- Wrong: Without the `&`, the borrow ends one line earlier. *There is no borrow after this line. The number was copied.*
- Wrong: The compiler does not check integers. *It does. References to integers follow the same rules as all others.*

### 18. Dangling references

*Lesson*

**The compiler says that `x` does not live long enough. What does that mean?**

- Correct: `x` goes out of scope, but a reference to it is still needed. *Either `x` has to exist longer, or the reference has to be used earlier.*
- Wrong: `x` is never used. *That is only a warning.*
- Wrong: The program takes too long to reach `x`. *This has nothing to do with time. It is about the part of the code in which `x` exists.*
- Wrong: `x` was moved before it was used. *That is error E0382, the use of a moved value.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 19. Returning references

*Lesson*

**Which of these functions can return a reference?**

- Correct: One that takes a `&Vec<String>` and returns the first name. *The name is in the caller's `Vec`, so it still exists after the call.*
- Correct: One that takes a `&String` and returns the same reference. *The string belongs to something outside of the function.*
- Wrong: One that creates a new string with `format!`. *The new `String` belongs to the function and is freed when it returns. The function has to return the `String` itself.*
- Wrong: One that clones a string and changes the clone. *The clone belongs to the function too, so the function has to return the `String` itself.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 20. Return a String or a reference

*Exercise*

If you change nothing: it does not compile, with error E0515, E0515.

#### Correct: A String for the new one, a reference for the old one

```rs
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
```

The app should accept it: all 6 tests pass.

#### Correct: Return a String from both

```rs
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    text
}

pub fn first(names: &Vec<String>) -> String {
    names[0].clone()
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Changing only the last line of label

```rs
pub fn label(name: &String, number: i32) -> &String {
    let text = format!("{number}. {name}");
    text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: Without the `&` it is a `String`, but the signature still says `&String`. Both have to match.

#### Wrong: Changing only the return type of label

```rs
pub fn label(name: &String, number: i32) -> String {
    let text = format!("{number}. {name}");
    &text
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: Now the signature says `String`, but the last line still returns a reference.

#### Wrong: Returning the name without the number

```rs
pub fn label(name: &String, number: i32) -> &String {
    println!("{number}. {name}");
    name
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
```

The app should reject it: 4 of 6 tests fail: “Label keeps every name as it is”, “Label puts the number in front”, “Label works for every number”, “Results do not disturb each other”.

Why it is wrong: `name` is a reference that the function was given, so it can return it, and this compiles. But the number is missing.

#### Wrong: Moving the name out of the Vec

```rs
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names[0]
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `names[0]` would move the string out of the `Vec` and leave a gap, which Rust doesn't allow. Return a reference or a clone.

#### Wrong: Repairing only one function

```rs
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    let name = names[0].clone();
    &name
}
```

The app should reject it: it does not compile, with error E0515.

Why it is wrong: `first` still returns a reference to its own clone.

#### Question after finishing

**Suppose that `first` returns `&names[0]`. What can't the caller do while the result is still needed?**

- Correct: Append a name to the `Vec`. *The result borrows the `Vec`. As long as it is needed, the `Vec` can only be read.*
- Wrong: Print the `Vec`. *Printing only reads it, and that is allowed.*
- Wrong: Call `first` again with the same `Vec`. *This creates another shared reference, and that is allowed.*
- Wrong: Read the result more than once. *You can use a reference as often as you like.*

### 21. Cause a borrow error on purpose

*Exercise*

If you change nothing: “It should be refused by the compiler, but it ran”.

#### Correct: Use the reference again at the end

```rs
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    println!("The first is {first}");
    depths.push(9);
    println!("All of them: {depths:?}");
    println!("The first is still {first}");
}
```

The app should accept it: “Correct”.

#### Correct: Read during a mutable borrow

```rs
fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    println!("All of them: {depths:?}");
    *first = 5;
}
```

The app should accept it: “Correct”.

#### Wrong: Two shared references

```rs
fn main() {
    let mut depths = vec![4, 7];
    depths.push(9);
    let first = &depths[0];
    let again = &depths[0];
    println!("The first is {first} and {again}");
    println!("All of them: {depths:?}");
}
```

The app should reject it: “It should be refused by the compiler, but it ran”.

Why it is wrong: `first` and `again` are both shared references, so they can exist at the same time. The program still compiles.

#### Wrong: Two mutable references

```rs
fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    depths.push(9);
    *first = 5;
    println!("All of them: {depths:?}");
}
```

The app should reject it: “Expected error E0502, but the compiler reported E0499”.

Why it is wrong: `first` is a mutable reference now, and `push` needs another one. This is an overlap too, but its error is E0499.

#### Wrong: Assigning a new Vec to depths

```rs
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths = vec![9];
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}
```

The app should reject it: “Expected error E0502, but the compiler reported E0506”.

Why it is wrong: `depths` gets a new value while it is borrowed. That is error E0506.

#### Wrong: Leaving out mut

```rs
fn main() {
    let depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}
```

The app should reject it: “E0502 is there, but so is another error: E0596”.

Why it is wrong: There is an E0502, but without `mut` there is also an E0596. The task asks for no other error.

### 22. Quiz: Borrowing

*Quiz*

The pass mark is 7 of 8. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **`list` is a mutable `Vec<i32>`. Which of these compile?**
   
   - Correct: `let a = &list; let b = &list; println!("{a:?} {b:?}");`. *Two shared references are fine.*
   - Correct: `let a = &mut list; a.push(3); println!("{list:?}");`. *`a` is not needed after the `push`, so its borrow has ended when `list` is printed.*
   - Wrong: `let a = &list; list.push(3); println!("{a:?}");`. *`a` is still needed below the `push`. A shared and a mutable borrow at the same time is E0502.*
   - Wrong: `let a = &mut list; let b = &mut list; a.push(3); b.push(4);`. *`a` is still needed when `b` is created. Two mutable borrows at the same time is E0499.*

2. **Connect each message to its cause.**
   
   - cannot borrow `x` as mutable because it is also borrowed as immutable goes to: `x` is changed while a shared reference to it is still needed
   - cannot borrow `x` as mutable more than once at a time goes to: There are two mutable references to `x` at the same time
   - `x` does not live long enough goes to: `x` goes out of scope, but a reference to it is still needed
   - cannot move out of `x` because it is borrowed goes to: `x` is moved while it is borrowed
   
   Why: *Mutable* means a borrow with `&mut`, and *immutable* means a shared one with `&`.

3. **In which line does the borrow of `top` end?**
   
   ```rust
   let mut marks = vec![9, 7];     // 1
   let top = &marks[0];            // 2
   let count = marks.len();        // 3
   println!("{top} of {count}");   // 4
   marks.push(5);                  // 5
   println!("{count}");            // 6
   ```
   
   - Correct: Line 4. *This is the last line that needs `top`. So the `push` in line 5 is fine.*
   - Wrong: Line 2. *The borrow starts there, but `top` is needed again later.*
   - Wrong: Line 3. *`marks.len()` is a second shared borrow. It doesn't end the first one.*
   - Wrong: Line 6. *Line 6 only needs `count`, which is an integer of its own.*

4. **`names` is a `Vec<String>`. You want to print every name and use the `Vec` again afterwards. Which loop do you write?**
   
   - Correct: `for name in &names { println!("{name}"); }`. *The loop only borrows the `Vec`.*
   - Wrong: `for name in names { println!("{name}"); }`. *This moves the `Vec` into the loop, so you can't use it afterwards.*
   - Wrong: `for name in *names { println!("{name}"); }`. *`names` is not a reference, so you can't dereference it like this. This doesn't compile.*
   - Wrong: `for name in names.len() { println!("{name}"); }`. *`names.len()` is a single number, and a loop can't go through that. This doesn't compile.*

5. **What does this print?**
   
   ```rust
   fn grow(size: &mut i32, step: i32) {
       *size += step;
   }
   
   fn main() {
       let mut boat = 10;
       let step = 5;
       grow(&mut boat, step);
       println!("{boat} {step}");
   }
   ```
   
   - Correct: `15 5`. *`boat` was borrowed mutably. `step` was copied into the function and didn't change.*
   - Wrong: `10 5`. *`*size += step` changes the integer that `size` points to, and that is `boat`.*
   - Wrong: `15 10`. *`grow` only changes the integer that `size` points to.*
   - Wrong: Nothing, because `step` was moved into the function. *Integers are copied, so `step` can still be used.*

6. **The return types of both functions are missing. Which function has to return a `String`, because a `&String` is not possible?**
   
   ```rust
   fn greeting(name: &String) -> ... {
       let text = format!("Hello, {name}");
       // return the text
   }
   
   fn leader(names: &Vec<String>) -> ... {
       let name = &names[0];
       // return the name
   }
   ```
   
   - Correct: Only `greeting`. *It creates a new string, which is freed when the function returns. In `leader`, the name belongs to the caller's `Vec`, so a reference is possible.*
   - Wrong: Only `leader`. *The name is in the caller's `Vec`, so it still exists after the call.*
   - Wrong: Both. *In `leader`, the string belongs to the caller, so a reference is possible.*
   - Wrong: Neither. *In `greeting`, the string belongs to the function. A reference to it would be dangling.*

7. **From “Stack and heap”: a `Vec<i32>` has length 4 and capacity 8. What happens when you `push` one more element?**
   
   - Correct: The element is stored in the existing buffer. *There is room for four more, so nothing has to be copied.*
   - Wrong: The `Vec` always gets a larger buffer. *It only does when the buffer is full.*
   - Wrong: The capacity becomes 9. *There is still room. And when the capacity does grow, it usually doubles.*

8. **From “Ownership”: when is the string freed?**
   
   ```rust
   fn main() {
       let a = String::from("hey");   // 1
       let b = a;                     // 2
       println!("{b}");               // 3
       drop(b);                       // 4
       println!("done");              // 5
   }
   ```
   
   - Correct: In line 4. *`b` has been the owner since line 2, and `drop` takes the string and frees it.*
   - Wrong: In line 2, when it is moved out of `a`. *A move frees nothing. The string only gets a new owner.*
   - Wrong: In line 3, because `b` is used there for the last time. *A borrow would end at its last use. But an owner keeps its value until it goes out of scope or the value is moved.*
   - Wrong: At the end of `main`. *That would be right without line 4.*

## Slices and strings

### 1. Slices: borrow part of a list

*Lesson*

**`depths` is `vec![4, 7, 9, 12]`. Connect each slice to its elements. Use every answer once.**

- `&depths[1..3]` goes to: `[7, 9]`
- `&depths[..3]` goes to: `[4, 7, 9]`
- `&depths[3..]` goes to: `[12]`
- `&depths[1..=3]` goes to: `[7, 9, 12]`

Why: `..` leaves out the end of the range, and `..=` includes it.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Slice parameters

*Lesson*

**`list` is a `Vec<i32>` with ten elements. Which calls of this function compile?**

```rust
fn highest(depths: &[i32]) -> i32
```

- Correct: `highest(&list)`. *Rust converts the reference to the vector to a slice of all its elements.*
- Correct: `highest(&list[2..5])`. *This is already a slice.*
- Correct: `highest(&[3, 8, 5])`. *A reference to an array is converted to a slice too.*
- Wrong: `highest(list)`. *The `&` is missing. This passes the vector itself, and the parameter is a reference.*
- Wrong: `highest(list[2..5])`. *The `&` is missing. Without it, this stands for the elements themselves, and their size isn't known at compile time.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. What a slice stores

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
16
```

### 4. Read numbers through a slice

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (rises_counts_the_days_with_more_water, rises_works_for_every_size, rises_works_for_short_lists, E0432).

#### Correct: Add up every part

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = total(&levels[..days]);
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should accept it: all 7 tests pass.

#### Correct: Update the sum

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut sum = total(&levels[..days]);
    let mut best = sum;
    for end in days..levels.len() {
        sum += levels[end] - levels[end - days];
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Starting at the first day

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 0..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = total(&levels[..days]);
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should reject it: 3 of 7 tests fail: “Rises counts the days with more water”, “Rises works for every size”, “Rises works for short lists”.

Why it is wrong: In the first iteration, `day - 1` would be below 0. A `usize` can't store that, so the program panics.

#### Wrong: Counting equal days

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] >= levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = total(&levels[..days]);
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should reject it: 2 of 7 tests fail: “Rises counts the days with more water”, “Rises works for every size”.

Why it is wrong: `>=` also counts a day with the same level. The task asks for a higher one.

#### Wrong: Stopping one part too early

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = total(&levels[..days]);
    for start in 0..levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should reject it: 4 of 7 tests fail: “Highest total can be below zero”, “Highest total finds the largest total”, “Highest total looks at both ends”, “Highest total works for every size”.

Why it is wrong: `0..levels.len() - days` doesn't include its end, and that is the last index where a part can start.

#### Wrong: Going past the end

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = total(&levels[..days]);
    for start in 0..levels.len() {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should reject it: 4 of 7 tests fail: “Highest total can be below zero”, “Highest total finds the largest total”, “Highest total looks at both ends”, “Highest total works for every size”.

Why it is wrong: A part that starts on one of the last days ends past the last element, so the range panics.

#### Wrong: Starting with 0

```rs
// This one is finished. Use it in highest_total.
pub fn total(levels: &[i32]) -> i32 {
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    sum
}

pub fn rises(levels: &[i32]) -> usize {
    let mut count = 0;
    for day in 1..levels.len() {
        if levels[day] > levels[day - 1] {
            count += 1;
        }
    }
    count
}

pub fn highest_total(levels: &[i32], days: usize) -> i32 {
    let mut best = 0;
    for start in 0..=levels.len() - days {
        let sum = total(&levels[start..start + days]);
        if sum > best {
            best = sum;
        }
    }
    best
}
```

The app should reject it: 2 of 7 tests fail: “Highest total can be below zero”, “Highest total works for every size”.

Why it is wrong: If every total is negative, none of them is greater than the initial 0.

### 5. Return slices and change elements

*Lesson*

**`depths` is a mutable `Vec<i32>` with four elements. Which calls of this function compile?**

```rust
fn clear(part: &mut [i32])
```

- Correct: `clear(&mut depths[2..])`. *This is a mutable slice of the last two elements.*
- Correct: `clear(&mut depths)`. *Rust converts the reference to the whole vector to a slice of all its elements.*
- Wrong: `clear(&depths[2..])`. *This is a shared slice. You can't change elements through it.*
- Wrong: `clear(depths[2..])`. *Without `&mut`, this stands for the elements themselves, and their size isn't known at compile time.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Split a slice and change its elements

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Two ranges and a loop

```rs
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Losing the element at the cut

```rs
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at + 1..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}
```

The app should reject it: 3 of 5 tests fail: “Cut returns both parts”, “Cut works at both ends”, “Cut works everywhere”.

Why it is wrong: `levels[at + 1..]` starts one element too late, so the element at index `at` is in neither part.

#### Wrong: Leaving out the `&`

```rs
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (levels[..at], levels[at..])
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}
```

The app should reject it: it does not compile, with error E0308, E0308.

Why it is wrong: Without `&`, the ranges stand for the elements themselves, and their size isn't known at compile time.

#### Wrong: Returning copies

```rs
pub fn cut(levels: &[i32], at: usize) -> (Vec<i32>, Vec<i32>) {
    (levels[..at].to_vec(), levels[at..].to_vec())
}

pub fn add_to_all(part: &mut [i32], by: i32) {
    for level in part {
        *level += by;
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0308, E0308, E0308, E0308, E0308).

Why it is wrong: `to_vec` creates two new vectors. The task asks for two slices.

#### Wrong: Taking a shared slice

```rs
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &[i32], by: i32) {
    for level in part {
        *level += by;
    }
}
```

The app should reject it: it does not compile, with error E0594.

Why it is wrong: You can't change elements through a `&[i32]`. The parameter must be a `&mut [i32]`.

#### Wrong: Taking a whole vector

```rs
pub fn cut(levels: &[i32], at: usize) -> (&[i32], &[i32]) {
    (&levels[..at], &levels[at..])
}

pub fn add_to_all(part: &mut Vec<i32>, by: i32) {
    for level in part {
        *level += by;
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0308, E0308, E0308, E0308, E0308).

Why it is wrong: A `&mut Vec<i32>` parameter doesn't accept part of a vector.

#### Question after finishing

**After `let (front, back) = cut(&list, 2);`, you still use `front` further down. What can you *not* do before that?**

- Correct: Call `list.push(3)`. *`front` borrows from `list`, and `push` needs a mutable borrow.*
- Wrong: Print `list`. *Printing needs only a shared reference, and there can be any number of those.*
- Wrong: Use `back`. *`front` and `back` are both shared references, so you can use both.*
- Wrong: Call `cut(&list, 1)`. *This creates more shared references, which is allowed.*

### 7. String literals, &str and String

*Lesson*

**`word` is a `String` with the value `harbour`. Connect each expression to its description. Use every answer once.**

- `word` goes to: Owns its characters on the heap
- `"harbour"` goes to: A `&str` that points to static memory
- `&word[..2]` goes to: A `&str` that points to the heap
- `word.len()` goes to: A `usize`

Why: Both slices have the type `&str`. It doesn't tell you where the characters are stored.

**A function counts the spaces in a string. Which parameter is best?**

- Correct: `text: &str`. *The function only reads the string, and `&str` accepts literals, slices and references to a `String`.*
- Wrong: `text: &String`. *This works, but it doesn't accept literals or slices.*
- Wrong: `text: String`. *This moves the string into the function, although it only needs to read it.*
- Wrong: `text: &mut String`. *This is a mutable reference, and counting doesn't change the string.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Change a string while a slice exists

*Predict*

**What happens when you run this program?**

- Correct: It doesn't compile, because `note` is still borrowed when it changes. *`first` is a slice of `note`, and the last line still uses it. Until then, `push_str` can't borrow `note` mutably.*
- Wrong: It prints `high`. *The first four bytes do stay the same. But `push_str` may move the string to a new place on the heap, and then `first` would point to freed memory.*
- Wrong: It doesn't compile, because `start` can't return a slice. *It can. The slice is part of the parameter `text`, so it doesn't point to anything that `start` owns.*
- Wrong: It panics. *The compiler finds the problem, so the program never runs. The range `..4` is fine, because the string is longer than that.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the compiler's error, E0502.

### 9. String methods: trim, split and lines

*Lesson*

**`line` is a `String` with a million characters. Which of these copy none of them?**

- Correct: `line.trim()`. *It returns a slice of `line`.*
- Correct: `&line[..10]`. *A slice is a pointer and a length.*
- Correct: `for word in line.split_whitespace()`. *Each `word` is a slice of `line`.*
- Wrong: `line.to_uppercase()`. *It returns a new `String`.*
- Wrong: `line.to_string()`. *It returns a new `String` with a copy of all characters.*

**How often does the body of `for part in "a,,b".split(',')` run?**

- Correct: 3 times. *The pieces are `a`, an empty string and `b`. `split` cuts at every comma.*
- Wrong: Twice. *There is also an empty string between the two commas.*
- Wrong: 4 times. *Two commas are two cuts, and two cuts make three pieces.*
- Wrong: Once. *The string is cut at each comma.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Return string slices

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (first_long_word_can_find_nothing, first_long_word_counts_bytes, first_long_word_finds_the_first_match, first_long_word_ignores_extra_spaces, first_long_word_works_for_every_length, E0432).

#### Correct: Loop over the words

```rs
pub fn first_long_word(text: &str, min: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= min {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}
```

The app should accept it: all 11 tests pass.

#### Wrong: Returning the last long word

```rs
pub fn first_long_word(text: &str, min: usize) -> &str {
    let mut found = "";
    for word in text.split_whitespace() {
        if word.len() >= min {
            found = word;
        }
    }
    found
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}
```

The app should reject it: 4 of 11 tests fail: “First long word counts bytes”, “First long word finds the first match”, “First long word ignores extra spaces”, “First long word works for every length”.

Why it is wrong: The loop doesn't stop at the first match, so a later word overwrites `found`.

#### Wrong: Asking for a longer word

```rs
pub fn first_long_word(text: &str, min: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() > min {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}
```

The app should reject it: 3 of 11 tests fail: “First long word counts bytes”, “First long word finds the first match”, “First long word works for every length”.

Why it is wrong: `>` leaves out a word with exactly `min` bytes. The task says *at least*.

#### Wrong: Returning the last of the longest words

```rs
pub fn first_long_word(text: &str, min: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= min {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() >= longest.len() {
            longest = word;
        }
    }
    longest
}
```

The app should reject it: 2 of 11 tests fail: “Longest word keeps every sign”, “Longest word returns the first of several”.

Why it is wrong: With `>=`, a word of the same length replaces the earlier one.

#### Wrong: Returning a `String`

```rs
pub fn first_long_word(text: &str, min: usize) -> &str {
    for word in text.split_whitespace() {
        if word.len() >= min {
            return word;
        }
    }
    ""
}

pub fn longest_word(text: &str) -> String {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest.to_string()
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0308).

Why it is wrong: The task asks for a slice. A `String` allocates a heap buffer that isn't needed here.

### 11. Split a line into fields

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Trim and convert each part

```rs
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim().to_string());
    }
    fields
}
```

The app should accept it: all 3 tests pass.

#### Wrong: Not trimming the parts

```rs
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.to_string());
    }
    fields
}
```

The app should reject it: 3 of 3 tests fail: “Fields keeps empty ones”, “Fields returns a list of strings”, “Fields works for every size”.

Why it is wrong: `split(',')` leaves the space after each comma.

#### Wrong: Pushing slices

```rs
pub fn fields(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for field in line.split(',') {
        fields.push(field.trim());
    }
    fields
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `trim` returns a `&str`, and the vector stores `String`s.

### 12. String methods: search and replace

*Lesson*

**`a` is a `String` with the value `high`. Which of these lines let you still use `a` afterwards?**

- Correct: `let b = format!("{a} tide");`. *`format!` only borrows its arguments.*
- Correct: `let b = a.replace('h', "H");`. *`replace` borrows `a` and returns a new `String`.*
- Correct: `let b = a.to_string() + " tide";`. *`+` moves the copy that `to_string` returned, not `a`.*
- Wrong: `let b = a + " tide";`. *`+` moves the `String` on its left.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Search a log and build file names

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Call the methods in a row

```rs
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Counting words instead of lines

```rs
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if !line.starts_with('#') {
            count += line.matches(word).count();
        }
    }
    count
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}
```

The app should reject it: 1 of 7 tests fails: “Count about counts lines”.

Why it is wrong: The last line of the log contains `tide` twice, but it is one line.

#### Wrong: Skipping every line that contains a #

```rs
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.contains('#') {
            count += 1;
        }
    }
    count
}

pub fn file_name(title: &str) -> String {
    let mut name = title.trim().to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}
```

The app should reject it: 1 of 7 tests fails: “Count about knows a note by its first character”.

Why it is wrong: Only a `#` at the start makes a line a comment. `tide #1` counts.

#### Wrong: Checking the ending too early

```rs
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn file_name(title: &str) -> String {
    let title = title.trim();
    let mut name = title.to_lowercase().replace(' ', "-");
    if !title.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}
```

The app should reject it: 1 of 7 tests fails: “File name adds the ending only once”.

Why it is wrong: `Tides.TXT` doesn't end with `.txt` before it is converted, so `.txt` is added twice.

#### Wrong: Not using the result of `trim`

```rs
pub fn count_about(log: &str, word: &str) -> usize {
    let mut count = 0;
    for line in log.lines() {
        if line.contains(word) && !line.starts_with('#') {
            count += 1;
        }
    }
    count
}

pub fn file_name(title: &str) -> String {
    title.trim();
    let mut name = title.to_lowercase().replace(' ', "-");
    if !name.ends_with(".txt") {
        name.push_str(".txt");
    }
    name
}
```

The app should reject it: 2 of 7 tests fail: “File name adds the ending only once”, “File name follows the rules”.

Why it is wrong: `trim` doesn't change `title`. It returns a slice, and this code ignores it.

#### Question after finishing

**`longest_word` returns a `&str`. Why does `file_name` have to return a `String`?**

- Correct: The file name is a new string that the function owns. *The function would drop it at the end, so a `&str` to it would be a dangling reference. `longest_word` returns part of the caller's string, which still exists.*
- Wrong: The file name can be longer than the title. *The length doesn't matter. What matters is who owns the string.*
- Wrong: A `&str` can contain only one word. *A `&str` can refer to any part of a string, or to all of it.*
- Wrong: A `&str` can't contain lower-case letters. *It can refer to any characters. It just can't change them.*

### 14. UTF-8: bytes and characters

*Lesson*

**Connect each goal to the code for it. Use every answer once.**

- Get the number of bytes goes to: `text.len()`
- Get the number of characters goes to: `text.chars().count()`
- Go through the characters one by one goes to: `for c in text.chars()`
- Go through the bytes one by one goes to: `for b in text.bytes()`

Why: `len()` and `bytes()` are about bytes, and `chars()` is about characters.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 15. Loop over characters and bytes

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Check each byte

```rs
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut after_space = true;
    for letter in name.chars() {
        if after_space && letter != ' ' {
            letters.push(letter);
        }
        after_space = letter == ' ';
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}
```

The app should accept it: all 6 tests pass.

#### Correct: Compare two lengths

```rs
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut after_space = true;
    for letter in name.chars() {
        if after_space && letter != ' ' {
            letters.push(letter);
        }
        after_space = letter == ' ';
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    text.len() == text.chars().count()
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Slicing the first byte of each word

```rs
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    for word in name.split_whitespace() {
        letters.push_str(&word[..1]);
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}
```

The app should reject it: 2 of 6 tests fail: “Initials works for every size”, “Initials works in other scripts”.

Why it is wrong: `&word[..1]` is one byte. For `Örjan`, it ends inside the `Ö`, so the program panics.

#### Wrong: Never resetting the `bool`

```rs
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut after_space = true;
    for letter in name.chars() {
        if after_space && letter != ' ' {
            letters.push(letter);
        }
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}
```

The app should reject it: 4 of 6 tests fail: “Initials ignores extra spaces”, “Initials takes one character per word”, “Initials works for every size”, “Initials works in other scripts”.

Why it is wrong: `after_space` stays `true`, so every character of the name is added.

#### Wrong: Adding the spaces too

```rs
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut after_space = true;
    for letter in name.chars() {
        if after_space {
            letters.push(letter);
        }
        after_space = letter == ' ';
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        if byte > 127 {
            return false;
        }
    }
    true
}
```

The app should reject it: 1 of 6 tests fails: “Initials ignores extra spaces”.

Why it is wrong: With two spaces in a row, the second one is also a character after a space.

#### Wrong: Returning in the first iteration

```rs
pub fn initials(name: &str) -> String {
    let mut letters = String::new();
    let mut after_space = true;
    for letter in name.chars() {
        if after_space && letter != ' ' {
            letters.push(letter);
        }
        after_space = letter == ' ';
    }
    letters
}

pub fn is_ascii_only(text: &str) -> bool {
    for byte in text.bytes() {
        return byte < 128;
    }
    true
}
```

The app should reject it: 2 of 6 tests fail: “Is ascii only looks at every character”, “Is ascii only works for every character”.

Why it is wrong: The result is `true` only if every byte is below 128, so the loop has to check them all.

### 16. Slice a UTF-8 string safely

*Lesson*

**`text` is a `&str` that a user typed, so it can contain anything. Which of these can never panic?**

- Correct: `&text[..]`. *This is the whole string.*
- Correct: `&text[text.len()..]`. *This starts at the end of the string, so it is always an empty slice.*
- Wrong: `&text[..1]`. *It panics if the string is empty, or if its first character takes more than one byte.*
- Wrong: `&text[..text.len() / 2]`. *The middle of the string can be inside a character.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 17. Bytes or characters?

*Predict*

**What does this program print?**

- Correct: `5 4 rg`. *There are five bytes and four characters. `J` is byte 0, `ö` is stored in the bytes 1 and 2, and `r` is byte 3.*
- Wrong: `5 4 g`. *Both lengths are right, but the range counts bytes. At which byte does each letter start?*
- Wrong: `4 4 g`. *`len()` doesn't count characters. How many bytes does each letter take?*
- Wrong: Nothing, because `&name[3..]` panics. *It would panic if byte 3 were inside a character. Which bytes does the `ö` take?*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
5 4 rg
```

### 18. Fix code that counts bytes

*Exercise*

If you change nothing: 5 of 7 tests fail: “Shorten counts characters”, “Shorten leaves short strings alone”, “Shorten works for every text”, “Underlined counts characters”, “Underlined works for every text”.

#### Correct: Count while you loop

```rs
pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (index, _) in text.char_indices() {
        if count == max {
            return &text[..index];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Checking only the length

```rs
pub fn shorten(text: &str, max: usize) -> &str {
    if max >= text.len() {
        return text;
    }
    &text[..max]
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}
```

The app should reject it: 2 of 7 tests fail: “Shorten counts characters”, “Shorten works for every text”.

Why it is wrong: The range no longer goes past the end, but it still counts bytes, so it can end inside a character.

#### Wrong: Returning nothing for short strings

```rs
pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (index, _) in text.char_indices() {
        if count == max {
            return &text[..index];
        }
        count += 1;
    }
    ""
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}
```

The app should reject it: 2 of 7 tests fail: “Shorten leaves short strings alone”, “Shorten works for every text”.

Why it is wrong: If the loop ends early, the string has at most `max` characters, and the function should return all of it.

#### Wrong: Counting one too many

```rs
pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (index, _) in text.char_indices() {
        count += 1;
        if count == max {
            return &text[..index];
        }
    }
    text
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}
```

The app should reject it: 4 of 7 tests fail: “Shorten counts characters”, “Shorten leaves short strings alone”, “Shorten works for every text”, “Shorten works in english”.

Why it is wrong: The count increases before the comparison, so the slice is one character too short.

#### Wrong: Returning a `String`

```rs
pub fn shorten(text: &str, max: usize) -> String {
    let mut short = String::new();
    let mut count = 0;
    for letter in text.chars() {
        if count < max {
            short.push(letter);
        }
        count += 1;
    }
    short
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}")
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0308).

Why it is wrong: The characters are right, but the task asks for a slice of the parameter.

#### Wrong: Ending with a newline

```rs
pub fn shorten(text: &str, max: usize) -> &str {
    let mut count = 0;
    for (index, _) in text.char_indices() {
        if count == max {
            return &text[..index];
        }
        count += 1;
    }
    text
}

pub fn underlined(title: &str) -> String {
    let line = "=".repeat(title.chars().count());
    format!("{title}\n{line}\n")
}
```

The app should reject it: 3 of 7 tests fail: “Underlined counts characters”, “Underlined works for every text”, “Underlined works in english”.

Why it is wrong: The task says that there is no newline at the end.

### 19. Quiz: slices and strings

*Quiz*

The pass mark is 8 of 9. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **Connect each type to what a variable of that type stores. Use every answer once.**
   
   - `String` goes to: A pointer, a length and a capacity, and it owns the bytes
   - `&str` goes to: A pointer to a byte of a string, and a length
   - `&String` goes to: Only a pointer to a variable that owns a string
   - `&[i32]` goes to: A pointer to an integer, and a length
   - `char` goes to: A single character
   
   Why: A slice stores its length because it can end anywhere. Only `String` owns memory on the heap and frees it.

2. **What does this print?**
   
   ```rust
   let marks = vec![3, 5, 8, 6];
   let part = &marks[1..];
   println!("{} {}", part[1], part.len());
   ```
   
   - Correct: `8 3`. *`part` starts at the 5, so its index 1 is the 8. It has three elements.*
   - Wrong: `5 3`. *The indexes of a slice start at 0. The 5 is at index 0 of `part`.*
   - Wrong: `8 4`. *The first element isn't in the slice, so the slice is shorter than the vector.*
   - Wrong: `5 4`. *A slice has its own indexes and its own length, and both start at its first element.*

3. **A function finds the largest number in a list and doesn't change the list. Which signature works for the most callers?**
   
   - Correct: `fn largest(list: &[i32]) -> i32`. *It accepts slices, and references to whole vectors and arrays.*
   - Wrong: `fn largest(list: &Vec<i32>) -> i32`. *It doesn't accept slices or arrays.*
   - Wrong: `fn largest(list: Vec<i32>) -> i32`. *It accepts only a whole vector, and it takes ownership of it.*
   - Wrong: `fn largest(list: &mut [i32]) -> i32`. *It needs a mutable reference, so a caller with a shared reference can't use it.*

4. **Where are the characters of `a`, `b` and `c` stored?**
   
   ```rust
   let a = "tide";
   let b = String::from(a);
   let c = &b[1..];
   ```
   
   - Correct: `a`: in static memory. `b` and `c`: in the same heap buffer. *`String::from` copies the characters to the heap, and `c` is a slice of that copy.*
   - Wrong: `a`: in static memory. `b` and `c`: in two heap buffers. *Creating a slice doesn't copy anything, so `c` has no heap buffer of its own.*
   - Wrong: All three: in static memory. *`b` is a `String`, and a `String` stores its characters on the heap.*
   - Wrong: `a`: on the stack. `b` and `c`: on the heap. *The stack contains only the pointer and the length of `a`. The characters are part of the compiled program.*

5. **`text` is a `&str` with a few words in it. Which of these allocate a new string on the heap?**
   
   - Correct: `text.replace("high", "low")`. *`replace` returns a new `String`.*
   - Correct: `text.to_string()`. *This returns a `String` with its own copy of the characters.*
   - Wrong: `text.trim()`. *The result is a slice of `text`.*
   - Wrong: `text.lines()`. *Each line is a slice of `text`.*
   - Wrong: `text.contains("high")`. *This returns a `bool`.*

6. **`name` is a mutable variable of the type `String`. Which of these cause a compiler error?**
   
   - Correct: `let first = name[0];`. *A string can't be indexed with a single integer.*
   - Correct: `let short = &name[..2]; name.push('!'); println!("{short}");`. *`short` borrows from `name`, and it is still used after the change.*
   - Wrong: `let short = &name[..2]; println!("{short}"); name.push('!');`. *The borrow has ended when `name` changes, so this compiles.*
   - Wrong: `let count = name.chars().count(); name.push('!'); println!("{count}");`. *`count` is a `usize` and doesn't borrow from `name`.*

7. **In UTF-8, each of the three letters of `γάλ` takes two bytes. What does this line do?**
   
   ```rust
   println!("{}", &"γάλ"[..2]);
   ```
   
   - Correct: It prints `γ`. *The range covers two bytes, and that is exactly the first letter.*
   - Wrong: It prints `γά`. *The range counts bytes, and these two letters take four.*
   - Wrong: It panics. *`[..1]` and `[..3]` would panic. After two bytes, the first letter is complete.*
   - Wrong: It doesn't compile. *You can use a range with a string. Only a single index is a compiler error.*

8. **From “Ownership”: what happens to `list` here?**
   
   ```rust
   let list = vec![4, 7];
   for depth in list {
       println!("{depth}");
   }
   ```
   
   - Correct: It is moved into the loop and dropped when the loop ends. *Without `&`, the loop takes ownership of the vector, so you can't use `list` afterwards.*
   - Wrong: The loop borrows it, so you can still use it afterwards. *For that, you would write `for depth in &list`.*
   - Wrong: The loop copies it, so you can still use it afterwards. *A `Vec` isn't `Copy`, because it owns memory on the heap.*
   - Wrong: It is empty afterwards, and you can push to it again. *`list` has been moved, so the compiler doesn't let you use it.*

9. **From “Borrowing”: `first` is a reference to an element of a vector, and it is used again later. Why does the compiler reject a `push` to the vector before that?**
   
   - Correct: `push` may move the elements to a new place on the heap, and then `first` would point to freed memory. *To rule this out, Rust doesn't let you change a value while a shared reference to it is in use.*
   - Wrong: `push` could overwrite the first element. *It adds an element at the end and doesn't overwrite any.*
   - Wrong: A vector can only be borrowed once. *There can be any number of shared references at the same time.*
   - Wrong: `first` owns part of the vector. *A reference never owns anything.*

## Borrow checker clinic

### 1. How to fix a borrow error

*Lesson*

**A function prints a string and doesn't need it afterwards. The caller still does. Which fix costs the least?**

- Correct: The function takes a reference. *It only reads the string, so a borrow is enough. Nothing is copied, and the caller stays the owner.*
- Wrong: The caller passes a clone. *This works, but it copies the whole string for a function that only reads it.*
- Wrong: The function clones the string and returns the clone. *This copies the whole string too, and the original is freed when the function returns.*
- Wrong: The caller creates the string again after the call. *This builds the same string a second time.*

**In which case is a clone the right fix?**

- Correct: A `Vec` stores a name, and a variable keeps the same name and changes it later. *Both need to own a string, and the two strings will differ. So there have to be two.*
- Wrong: A function counts the letters of a name. *It only reads the name. A reference is enough.*
- Wrong: A name is pushed to a `Vec`, and it isn't used anywhere else. *Then it can move into the `Vec`.*
- Wrong: Two functions print the same name, one after the other. *Pass a reference to each of them. Several shared references are fine.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Fix a move inside a loop

*Exercise*

If you change nothing: it does not compile, with error E0382.

#### Correct: The usual way: borrow the name

```rs
fn label(name: &str, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
```

The app should accept it: all 7 tests pass.

#### Correct: Clone the name in every iteration

```rs
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name.clone(), number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Cloning once before the loop

```rs
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let kept = name.clone();
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&format!("{copies} times {kept}"));
    sheet
}
```

The app should reject it: it does not compile, with error E0382.

Why it is wrong: The last line works now, but the loop still moves `name` in its first iteration. In the second iteration it is gone.

#### Wrong: Changing only the call

```rs
fn label(name: String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The call passes a reference now, but the signature of `label` still asks for a `String`. Both have to match.

#### Wrong: Cloning inside of label

```rs
fn label(name: String, number: usize) -> String {
    let copy = name.clone();
    format!("{number}. {copy}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
```

The app should reject it: it does not compile, with error E0382.

Why it is wrong: By then, `name` has already moved into `label`.

#### Wrong: Leaving the name out of the last line

```rs
fn label(name: &String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 1..=copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times"));
    sheet
}
```

The app should reject it: 7 of 7 tests fail: “Every sheet stands alone”, “Keeps every name as it is”, “Makes only the last line for no copies”, “Makes the sheet from the example”, “Works for a name with spare room”, “Works for every number of copies”, “Works for names of every length”.

Why it is wrong: It compiles, because `name` isn't used after the loop any more. But the last line is no longer what the task asks for.

#### Wrong: Counting from 0

```rs
fn label(name: &String, number: usize) -> String {
    format!("{number}. {name}\n")
}

pub fn print_labels(name: String, copies: usize) -> String {
    let mut sheet = String::new();
    for number in 0..copies {
        sheet.push_str(&label(&name, number));
    }
    sheet.push_str(&format!("{copies} times {name}"));
    sheet
}
```

The app should reject it: 6 of 7 tests fail: “Every sheet stands alone”, “Keeps every name as it is”, “Makes the sheet from the example”, “Works for a name with spare room”, “Works for every number of copies”, “Works for names of every length”.

Why it is wrong: The first label has the number 1. `0..copies` starts at 0.

#### Question after finishing

**Suppose `label` keeps its signature, and you call it with `name.clone()`. How many clones of the name does a sheet with 100 labels need?**

- Correct: 100. *Each iteration makes a clone, and `label` frees it when it returns. With a reference, there would be none.*
- Wrong: 1. *Each call uses up its clone, so every iteration needs a new one.*
- Wrong: None, because `clone` only copies the pointer. *`clone` allocates a new heap buffer and copies the characters. Copying only the pointer, length and capacity is what a move does.*
- Wrong: 99, because the last iteration can move the original. *You could write it that way, but not with this call, and the last line of the sheet still needs `name`.*

### 3. Borrow errors with a Vec

*Lesson*

**`depths` is `[4, 7, 9]`, and `first` is the index 0. What is `depths[first]` after `depths.remove(0);`?**

- Correct: `7`. *The other elements moved to lower indexes, so `7` is at index 0 now. The program compiles, but `first` no longer belongs to the `4`.*
- Wrong: `4`. *The `4` has been removed. An index doesn't keep an element in the `Vec`.*
- Wrong: Nothing, because the compiler rejects it. *An index borrows nothing, so the compiler has no reason to reject it.*
- Wrong: Nothing, because the program panics. *Two elements are left, so index 0 is in bounds.*

**`names` is a `Vec<String>`. You print the first name after a `names.push(...)`, and the `Vec` keeps all its names. Which line compiles?**

- Correct: `let first = names[0].clone();`. *`first` owns a string of its own, so `names` isn't borrowed during the `push`.*
- Wrong: `let first = &names[0];`. *`first` borrows `names`, and it is still used after the `push`.*
- Wrong: `let first = names[0];`. *A `String` isn't `Copy`, so this would move it out of the `Vec`.*
- Wrong: `let first = &names[0][..];`. *This is a string slice, and it borrows from `names` too.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. Fix a push during a borrow

*Exercise*

If you change nothing: it does not compile, with error E0502.

#### Correct: The usual way: build the message before the push

```rs
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    let message = if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    };
    names.push(new.to_string());
    message
}
```

The app should accept it: all 8 tests pass.

#### Correct: Clone the longest name

```rs
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names).clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Looking for the longest name after the push

```rs
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    names.push(new.to_string());
    let old = longest(names);
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}
```

The app should reject it: 6 of 8 tests fail: “A longer name”, “Any name stays as it is”, “Several names one after the other”, “The first of several long names counts”, “The longest name can be at every index”, “Works for names of every length”.

Why it is wrong: It compiles, but the new name is in the `Vec` by then. A long new name is compared with itself, so it is never longer.

#### Wrong: Copying with *

```rs
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = *longest(names);
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `*` would copy an integer. A `String` isn't `Copy`, so this line would move it out of the `Vec`.

#### Wrong: Pushing to a clone

```rs
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    let mut copy = names.clone();
    copy.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}
```

The app should reject it: 8 of 8 tests fail: “A longer name”, “A name of the same length”, “A shorter name”, “Any name stays as it is”, “Several names one after the other”, “The first of several long names counts”, “The longest name can be at every index”, “Works for names of every length”.

Why it is wrong: The clone gets the new name and is then freed. The caller's `Vec` stays the same.

#### Wrong: Pushing only a longer name

```rs
fn longest(names: &[String]) -> &String {
    let mut found = &names[0];
    for name in names {
        if name.len() > found.len() {
            found = name;
        }
    }
    found
}

pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = longest(names);
    if new.len() > old.len() {
        let message = format!("{new} is longer than {old}.");
        names.push(new.to_string());
        message
    } else {
        format!("{new} isn't longer than {old}.")
    }
}
```

The app should reject it: 6 of 8 tests fail: “A name of the same length”, “A shorter name”, “Any name stays as it is”, “Several names one after the other”, “The first of several long names counts”, “The longest name can be at every index”.

Why it is wrong: The new name belongs in the `Vec` in both cases.

#### Wrong: Taking the first name as the longest

```rs
pub fn add_name(names: &mut Vec<String>, new: &str) -> String {
    let old = names[0].clone();
    names.push(new.to_string());
    if new.len() > old.len() {
        format!("{new} is longer than {old}.")
    } else {
        format!("{new} isn't longer than {old}.")
    }
}
```

The app should reject it: 8 of 8 tests fail: “A longer name”, “A name of the same length”, “A shorter name”, “Any name stays as it is”, “Several names one after the other”, “The first of several long names counts”, “The longest name can be at every index”, “Works for names of every length”.

Why it is wrong: The names aren't sorted by length. The longest one can be at any index.

#### Question after finishing

**Suppose `names` were a `Vec<i32>` and `longest` returned a `&i32`. Which fix works then, but not with strings?**

- Correct: Copying the element with `*`. *An `i32` is `Copy`, so `let old = *longest(names);` copies it, and the borrow ends on the same line. With a `String`, that would be a move, and the compiler rejects it.*
- Wrong: Building the message before the `push`. *This works for integers and for strings.*
- Wrong: Leaving the code as it is. *This doesn't work. `longest` would still return a reference into the `Vec`, and `push` could still move the elements.*
- Wrong: Calling `clone` on the reference. *This works for integers and for strings.*

### 5. Fix two mutable borrows

*Exercise*

If you change nothing: it does not compile, with error E0499, E0499.

#### Correct: The usual way: use swap and an integer

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}
```

The app should accept it: all 10 tests pass.

#### Correct: Clone the names, and check for equal indexes

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    let kept = names[a].clone();
    names[a] = names[b].clone();
    names[b] = kept;
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    if from != to {
        bags[to] += bags[from];
        bags[from] = 0;
    }
}
```

The app should accept it: all 10 tests pass.

#### Wrong: Making one of them a shared reference

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    let first = &mut names[a];
    let second = &names[b];
    let kept = first.clone();
    *first = second.clone();
    names[b] = kept;
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}
```

The app should reject it: it does not compile, with error E0502.

Why it is wrong: A shared and a mutable reference into the same slice can't be in use at the same time either.

#### Wrong: Not keeping the first name

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names[a] = names[b].clone();
    names[b] = names[a].clone();
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] += count;
}
```

The app should reject it: 4 of 10 tests fail: “Swap seats exchanges two names”, “Swap seats keeps every name as it is”, “Swap seats works for any two seats”, “Swap seats works in long lists”.

Why it is wrong: The first line overwrites the name at index `a`. The second line then copies the same name back.

#### Wrong: Losing the bags when both indexes are equal

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    bags[to] += bags[from];
    bags[from] = 0;
}
```

The app should reject it: 3 of 10 tests fail: “Move bags to the same seat changes nothing”, “Move bags works for any two seats”, “Move bags works in long lists”.

Why it is wrong: First the number is doubled, then it is set to 0. This is the kind of bug the borrow rule prevents: two mutable references could refer to the same element.

#### Wrong: Leaving the bags on the first seat

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    if from != to {
        bags[to] += bags[from];
    }
}
```

The app should reject it: 4 of 10 tests fail: “Move bags puts them on top”, “Move bags works for any number of bags”, “Move bags works for any two seats”, “Move bags works in long lists”.

Why it is wrong: The bags arrive on the second seat, but they are still counted on the first one.

#### Wrong: Overwriting the bags on the second seat

```rs
pub fn swap_seats(names: &mut [String], a: usize, b: usize) {
    names.swap(a, b);
}

pub fn move_bags(bags: &mut [i32], from: usize, to: usize) {
    let count = bags[from];
    bags[from] = 0;
    bags[to] = count;
}
```

The app should reject it: 4 of 10 tests fail: “Move bags puts them on top”, “Move bags works for any number of bags”, “Move bags works for any two seats”, “Move bags works in long lists”.

Why it is wrong: The bags are added to the ones already there. `=` replaces that number.

#### Question after finishing

**`&mut names[a]` and `&mut names[b]` refer to different elements if `a` and `b` differ. Why does the compiler still reject them?**

- Correct: The compiler doesn't check whether `a` and `b` are equal, so it treats each line as a borrow of the whole slice. *If they were equal, there would be two mutable references to the same string.*
- Wrong: An element can't be changed through a reference. *It can. One mutable reference at a time is fine.*
- Wrong: Only a `Vec` can be changed, and `names` is a slice. *A `&mut [String]` lets you change the elements, for example with `names[a] = ...`.*
- Wrong: The elements could move to a larger heap buffer. *That can happen when you `push` to a `Vec`. The length of a slice can't change.*

**What does `names.swap(a, b)` do in memory?**

- Correct: It exchanges the pointer, length and capacity of the two strings. *The heap buffers stay where they are, so it costs the same for short and long strings.*
- Wrong: It copies both strings into new heap buffers. *Two clones would do that. `swap` allocates nothing.*
- Wrong: It moves all elements between the two indexes by one. *Only two elements change.*
- Wrong: It creates a new `Vec` with the names in the new order. *It changes the existing elements.*

### 6. Fix a loop that grows its own Vec

*Exercise*

If you change nothing: it does not compile, with error E0499.

#### Correct: The usual way: collect the new parcels first

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra: Vec<i32> = Vec::new();
    for parcel in &mut parcels {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            extra.push(half);
        }
    }
    for parcel in extra {
        parcels.push(parcel);
    }
    parcels
}
```

The app should accept it: all 7 tests pass.

#### Correct: Loop over the indexes

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
    }
    parcels
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Looping until the end of the growing Vec

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut i = 0;
    while i < parcels.len() {
        if parcels[i] > 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
        i += 1;
    }
    parcels
}
```

The app should reject it: 5 of 7 tests fail: “Finds a heavy parcel at every place”, “Never splits a parcel twice”, “Splits the example”, “Works for every size”, “Works for every weight”.

Why it is wrong: `parcels.len()` is evaluated again before every iteration, so the loop reaches the new parcels and splits them too.

#### Wrong: Looping over a shared reference

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for parcel in &parcels {
        if *parcel > 20 {
            parcels.push(*parcel / 2);
        }
    }
    parcels
}
```

The app should reject it: it does not compile, with error E0502.

Why it is wrong: The loop still borrows `parcels`, so `push` is rejected. And `parcel` can't be changed through a shared reference.

#### Wrong: Looping over a clone

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for parcel in &mut parcels.clone() {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            parcels.push(half);
        }
    }
    parcels
}
```

The app should reject it: 6 of 7 tests fail: “Finds a heavy parcel at every place”, “Never splits a parcel twice”, “Splits the example”, “Works for every size”, “Works for every weight”, “Works when the list has spare room”.

Why it is wrong: `push` works now. But `*parcel -= half` changes the clone, so the parcels in the original `Vec` keep their full weight.

#### Wrong: Dropping the new parcels

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    let mut extra: Vec<i32> = Vec::new();
    for parcel in &mut parcels {
        if *parcel > 20 {
            let half = *parcel / 2;
            *parcel -= half;
            extra.push(half);
        }
    }
    parcels
}
```

The app should reject it: 6 of 7 tests fail: “Finds a heavy parcel at every place”, “Never splits a parcel twice”, “Splits the example”, “Works for every size”, “Works for every weight”, “Works when the list has spare room”.

Why it is wrong: They are stored in a second `Vec`, but never added to `parcels`.

#### Wrong: Splitting a parcel of exactly 20

```rs
pub fn split_heavy(mut parcels: Vec<i32>) -> Vec<i32> {
    for i in 0..parcels.len() {
        if parcels[i] >= 20 {
            let half = parcels[i] / 2;
            parcels[i] -= half;
            parcels.push(half);
        }
    }
    parcels
}
```

The app should reject it: 3 of 7 tests fail: “Leaves light parcels alone”, “Works for every size”, “Works for every weight”.

Why it is wrong: Only parcels that weigh more than 20 are split.

#### Question after finishing

**What are the advantage and the disadvantage of looping over the indexes here?**

- Correct: It needs no second `Vec`, but the compiler can't check that an index still belongs to the same element. *While a reference is in use, the compiler rejects changes to the `Vec`. An index is just an integer, so there is no such check.*
- Wrong: It needs no second `Vec`, but it allocates memory for every parcel. *`parcels[i]` copies one integer. That allocates nothing.*
- Wrong: It is always safe, but it needs more memory. *It needs less memory, and you have to make sure yourself that the indexes are right.*
- Wrong: There is no difference, because both versions compile. *Both return the right result here. They differ in memory use and in what the compiler checks for you.*

**Suppose Rust allowed `for number in &numbers { numbers.push(*number); }`, and the loop ran until the end of the `Vec`. What would happen?**

- Correct: The loop would never end, because every iteration adds an element. *The end moves away as fast as the loop advances. And when `push` needs a larger heap buffer, the loop would read from memory that has been freed.*
- Wrong: The `Vec` would be twice as long, and then the loop would end. *That happens if the number of iterations is fixed at the start, as with `0..numbers.len()`.*
- Wrong: Nothing, because `push` waits until the loop has ended. *`push` changes the `Vec` right away.*
- Wrong: The `Vec` would stay the same, because the loop has a copy. *`&numbers` borrows the `Vec` itself. Nothing is copied.*

### 7. Moving a value out of a Vec

*Lesson*

**`shelf` is `["Emma", "Dune", "Nana"]`. What is `shelf[1]` after `shelf.remove(0);`?**

- Correct: `Nana`. *The two elements after the removed one shifted one place toward the start. `Dune` is at index 0 now, and `Nana` is at index 1.*
- Wrong: `Dune`. *`Dune` was at index 1 before. Now it is at index 0.*
- Wrong: Nothing, because index 1 is empty now. *A `Vec` has no empty elements. The ones after the removed element shift toward the start.*
- Wrong: The program panics. *Two elements are left, so index 1 exists. Index 2 would panic.*

**Which of these lines cause error E0507? `names` is a `Vec<String>`, and `depths` is a `Vec<i32>`.**

- Correct: `let name = names[0];`. *This would move a `String` out of the `Vec`.*
- Wrong: `let depth = depths[0];`. *An `i32` is `Copy`, so it is copied. The `Vec` keeps its element.*
- Wrong: `let name = &names[0];`. *This only borrows the element.*
- Wrong: `let length = names[0].len();`. *`len` only borrows the string, and returns an integer.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Fix a move out of a Vec

*Exercise*

If you change nothing: it does not compile, with error E0508, E0507.

#### Correct: The usual way: borrow in one, remove in the other

```rs
pub fn announce(shelf: &[String], index: usize) -> String {
    let title = &shelf[index];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    shelf.remove(index)
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Returning a clone

```rs
pub fn announce(shelf: &[String], index: usize) -> String {
    let title = &shelf[index];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    shelf[index].clone()
}
```

The app should reject it: 4 of 7 tests fail: “Both work for every size”, “Hand out takes the book off the shelf”, “Hand out works for every title”, “The shelf can be emptied”.

Why it is wrong: The function returns the right title, but the book is still on the shelf.

#### Wrong: Borrowing in both functions

```rs
pub fn announce(shelf: &[String], index: usize) -> String {
    let title = &shelf[index];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    let title = &shelf[index];
    title
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: This is right for `announce`. But `hand_out` returns a `String`, and a reference isn't one.

#### Wrong: Removing in both functions

```rs
pub fn announce(shelf: &[String], index: usize) -> String {
    let title = shelf.remove(index);
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    shelf.remove(index)
}
```

The app should reject it: it does not compile, with error E0599.

Why it is wrong: `announce` only gets a slice, and a slice has no method `remove`. It doesn't need one, because the book stays on the shelf.

#### Wrong: Reading the title after removing the book

```rs
pub fn announce(shelf: &[String], index: usize) -> String {
    let title = &shelf[index];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    shelf.remove(index);
    if index < shelf.len() {
        shelf[index].clone()
    } else {
        String::new()
    }
}
```

The app should reject it: 4 of 7 tests fail: “Both work for every size”, “Hand out gives the book”, “Hand out works for every title”, “The shelf can be emptied”.

Why it is wrong: After `remove`, the next book is at that index. So the function returns the wrong title.

#### Wrong: Leaving an empty string on the shelf

```rs
pub fn announce(shelf: &[String], index: usize) -> String {
    let title = &shelf[index];
    format!("Today we read {title}.")
}

pub fn hand_out(shelf: &mut Vec<String>, index: usize) -> String {
    let title = shelf[index].clone();
    shelf[index] = String::new();
    title
}
```

The app should reject it: 4 of 7 tests fail: “Both work for every size”, “Hand out takes the book off the shelf”, “Hand out works for every title”, “The shelf can be emptied”.

Why it is wrong: The title is returned, but the shelf still has an empty string at that index.

#### Question after finishing

**`hand_out` could also be written as `let title = shelf[index].clone(); shelf.remove(index); title`. What does this do that `shelf.remove(index)` alone doesn't?**

- Correct: It clones the title and then frees the original. *`remove` returns the original `String`. Here the result isn't used, so the original is freed right away.*
- Wrong: It keeps the title on the shelf. *Both versions remove the book from the shelf.*
- Wrong: It shifts the later books twice. *Both versions call `remove` once, so the later books shift once.*
- Wrong: Nothing, both do the same work. *The result is the same, but this version allocates a heap buffer and copies the title.*

### 9. Move an element to another Vec

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: The usual way: remove, then push

```rs
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let person = from.remove(index);
        to.push(person);
    }
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Pushing a clone

```rs
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from[index].clone());
    }
}
```

The app should reject it: 5 of 6 tests fail: “Any name stays as it is”, “Moves one person”, “The other queue can be empty”, “There and back”, “Works for every size”.

Why it is wrong: The person joins the second queue, but is still in the first one.

#### Wrong: Not checking the index

```rs
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    let person = from.remove(index);
    to.push(person);
}
```

The app should reject it: 3 of 6 tests fail: “An index out of bounds changes nothing”, “There and back”, “Works for every size”.

Why it is wrong: `remove` panics if the index is out of bounds.

#### Wrong: Allowing an index that equals the length

```rs
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index <= from.len() {
        to.push(from.remove(index));
    }
}
```

The app should reject it: 2 of 6 tests fail: “An index out of bounds changes nothing”, “Works for every size”.

Why it is wrong: The last element is at index `from.len() - 1`, so `from.len()` is already out of bounds.

#### Wrong: Moving the element with an index

```rs
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        to.push(from[index]);
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `from[index]` would move the string out of the `Vec` and leave a gap. The compiler rejects that.

#### Wrong: Putting the person at the front

```rs
pub fn change_queue(from: &mut Vec<String>, to: &mut Vec<String>, index: usize) {
    if index < from.len() {
        let person = from.remove(index);
        to.insert(0, person);
    }
}
```

The app should reject it: 4 of 6 tests fail: “Any name stays as it is”, “Moves one person”, “There and back”, “Works for every size”.

Why it is wrong: The person joins the second queue at the end.

#### Question after finishing

**What happens if you call `change_queue(&mut queue, &mut queue, 0);`, with the same `Vec` twice?**

- Correct: The compiler rejects the call. *These would be two mutable references to the same `Vec` at the same time. Two different `Vec`s are fine, because each has only one.*
- Wrong: The first person moves to the end of the queue. *That is what the function body would do, but the call doesn't compile.*
- Wrong: The program panics. *The borrow rules are checked by the compiler, before the program runs.*
- Wrong: Nothing changes. *The program doesn't run at all, because the call doesn't compile.*

### 10. Fix a dangling string slice

*Exercise*

If you change nothing: it does not compile, with error E0597.

#### Correct: The usual way: borrow from the articles

```rs
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = "";
    for article in articles {
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    tidy(longest)
}
```

The app should accept it: all 10 tests pass.

#### Correct: Store a String in longest

```rs
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = line.to_string();
        }
    }
    longest
}
```

The app should accept it: all 10 tests pass.

#### Wrong: Declaring clean before the loop

```rs
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = "";
    let mut clean;
    for article in articles {
        clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest.to_string()
}
```

The app should reject it: it does not compile, with error E0506.

Why it is wrong: The variable now lives long enough, but its value doesn't. Each iteration assigns a new `String` to `clean` while `longest` may still borrow the old one.

#### Wrong: Taking a slice of the slice

```rs
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = "";
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() > longest.len() {
            longest = &line[..];
        }
    }
    longest.to_string()
}
```

The app should reject it: it does not compile, with error E0597.

Why it is wrong: `&line[..]` still refers to the string that `clean` owns.

#### Wrong: Never tidying the headline

```rs
fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = "";
    for article in articles {
        let line = first_line(article);
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest.to_string()
}
```

The app should reject it: 6 of 10 tests fail: “Every call stands alone”, “Finds it at every place”, “Finds the longest headline”, “Takes the first of several”, “Tidies every headline”, “Works for headlines of every length”.

Why it is wrong: Slices of the articles live long enough, but the result still contains `_`.

#### Wrong: Returning the last of several

```rs
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = String::new();
    for article in articles {
        let clean = tidy(article);
        let line = first_line(&clean);
        if line.len() >= longest.len() {
            longest = line.to_string();
        }
    }
    longest
}
```

The app should reject it: 2 of 10 tests fail: “Takes the first of several”, “Works for headlines of every length”.

Why it is wrong: With `>=`, a headline of the same length replaces the earlier one.

#### Wrong: Comparing whole articles

```rs
fn tidy(article: &str) -> String {
    article.replace("_", " ")
}

fn first_line(text: &str) -> &str {
    for line in text.lines() {
        if line != "" {
            return line;
        }
    }
    ""
}

pub fn longest_headline(articles: &[String]) -> String {
    let mut longest = String::new();
    for article in articles {
        if article.len() > longest.len() {
            longest = tidy(article);
        }
    }
    first_line(&longest).to_string()
}
```

The app should reject it: 2 of 10 tests fail: “Finds it at every place”, “Only the first line counts”.

Why it is wrong: A long article can have a short headline. Only the first lines count.

#### Question after finishing

**There are 1000 long articles. Which version creates the fewest new strings?**

- Correct: Compare slices of the original articles, and tidy only the longest headline. *It creates one short string at the end. Everything before that only reads.*
- Wrong: Make `longest` a `String`, and tidy every article first. *It copies few headlines, but it creates a tidied `String` for each of the 1000 articles.*
- Wrong: Store all tidied articles in a `Vec` until the end. *It creates 1000 tidied strings, and all of them stay in memory at the same time.*
- Wrong: They all create the same number, because they return the same result. *The result is the same, but the number of strings created on the way isn't.*

### 11. Fix three borrow errors

*Exercise*

If you change nothing: it does not compile, with error E0382, E0502, E0515.

#### Correct: The usual way: no clones

```rs
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let number = room.len() + 1;
    let sentence = format!("{name}, you are number {number}.");
    room.push(name);
    sentence
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    let left = room.len();
    format!("{next}, come in. {left} waiting.")
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}
```

The app should accept it: all 10 tests pass.

#### Wrong: Counting before the push

```rs
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len());
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}
```

The app should reject it: 4 of 10 tests fail: “A whole morning”, “Arrive says the number”, “Arrive works for every name”, “Arrive works until the room is full”.

Why it is wrong: Before `push`, the `Vec` is one element shorter. The new person has the next number.

#### Wrong: Not removing the person

```rs
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = &room[0];
    let left = room.len() - 1;
    format!("{next}, come in. {left} waiting.")
}

pub fn door_sign(doctor: &str, free: bool) -> String {
    let state = if free { "free" } else { "busy" };
    format!("{doctor} is {state}")
}
```

The app should reject it: 3 of 10 tests fail: “A whole morning”, “Call next takes the person out”, “Call next works until the room is empty”.

Why it is wrong: Without `remove`, there is no borrow error. But the same person is called every time.

#### Wrong: Returning a slice of sign

```rs
pub fn arrive(room: &mut Vec<String>, name: String) -> String {
    let text = format!("{name}, you are number {}.", room.len() + 1);
    room.push(name);
    text
}

pub fn call_next(room: &mut Vec<String>) -> String {
    let next = room.remove(0);
    format!("{next}, come in. {} waiting.", room.len())
}

pub fn door_sign(doctor: &str, free: bool) -> &str {
    let state = if free { "free" } else { "busy" };
    let sign = format!("{doctor} is {state}");
    &sign[..]
}
```

The app should reject it: it does not compile, with error E0515.

Why it is wrong: `&sign[..]` still refers to `sign`, and `sign` is freed when the function returns.

#### Question after finishing

**Connect each line to what it costs. Use every answer once.**

- `room.push(name.clone());` goes to: A new heap buffer with a copy of the name
- `let next = room.remove(0);` goes to: No allocation, but all later elements shift one place
- `let next = &room[0];` goes to: One address, and `room` can't change while it is in use

Why: A clone costs memory, a move takes the value from its owner, and a borrow restricts the owner while it lasts.

## Structs and enums

### 1. Structs

*Lesson*

**`boat` is an instance of `Boat`, created with `let boat = ...`, without `mut`. Which of these lines compile?**

- Correct: `let seats = boat.seats;`. *This reads a field, and a `u32` is copied.*
- Correct: `let name = &boat.name;`. *You can borrow a single field.*
- Wrong: `boat.seats = 6;`. *`boat` isn't `mut`, so none of its fields can change.*
- Wrong: `let seats = boat.1;`. *The fields of this struct have names, not numbers.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Define a struct

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Compare with the free seats

```rs
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}
```

The app should accept it: all 7 tests pass.

#### Correct: Calculate how many can board

```rs
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let boarding = people.min(free_seats(ferry));
    ferry.passengers += boarding;
    people - boarding
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Turning everybody away

```rs
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    people - free
}
```

The app should reject it: 3 of 7 tests fail: “Board several times”, “Board with too many people”, “Board works for every size”.

Why it is wrong: If there isn't room for everyone, some of them can still board. The task says that people board until the ferry is full.

#### Wrong: Returning the wrong group

```rs
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    free
}
```

The app should reject it: 3 of 7 tests fail: “Board several times”, “Board with too many people”, “Board works for every size”.

Why it is wrong: The function returns how many people boarded, and the task asks for those who stay behind.

#### Wrong: Private fields

```rs
pub struct Ferry {
    name: String,
    seats: u32,
    passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0616, E0616, E0616, E0616, E0616, E0616, E0616, E0616).

Why it is wrong: Without `pub`, the tests can't read the fields.

#### Wrong: Leaving out a field

```rs
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}
```

The app should reject it: it does not compile, with error E0063.

Why it is wrong: Every field needs a value, even if it is 0.

#### Wrong: Borrowing to read only

```rs
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}
```

The app should reject it: it does not compile, with error E0594, E0594.

Why it is wrong: Through a `&Ferry`, the function can't change any fields.

### 3. Print and compare structs

*Lesson*

**The compiler rejects `if start == end`, where both are of the type `Position`. It says that the binary operation `==` cannot be applied to type `Position`. What is missing?**

- Correct: `PartialEq` in the `derive` line of `Position`. *`PartialEq` is the trait for `==` and `!=`.*
- Wrong: `Debug` in the `derive` line of `Position`. *`Debug` is the trait for printing with `{:?}`.*
- Wrong: An `&` in front of `start` and `end`. *This compares two references, and Rust then compares the values they refer to. That needs the same trait.*
- Wrong: `pub` in front of the fields. *`pub` makes a field visible to other files. It has nothing to do with `==`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 4. A struct in memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
Alma 6
```

### 5. Move, clone and copy structs

*Lesson*

**Which of these structs can derive `Copy`?**

- Correct: `struct Size { width: f64, height: f64 }`. *Both fields are `Copy`.*
- Correct: `struct Seat { row: u32, letter: char }`. *`u32` and `char` are both `Copy`.*
- Wrong: `struct Guest { name: String, age: u32 }`. *A `String` owns memory on the heap, so it isn't `Copy`.*
- Wrong: `struct Depths { all: Vec<i32> }`. *A `Vec` owns memory on the heap too, although its elements are `Copy`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Derive traits for your structs

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Create a new route from the old fields

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}
```

The app should accept it: all 7 tests pass.

#### Correct: Clone the route and change it

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    let mut back = route.clone();
    back.start = route.end;
    back.end = route.start;
    back
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Deriving `Copy` for `Route`

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}
```

The app should reject it: it does not compile, with error E0204.

Why it is wrong: A `Route` contains a `String`, which isn't `Copy`, so the route can't be either.

#### Wrong: Forgetting `Copy` for `Position`

```rs
#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}
```

The app should reject it: it does not compile, with error E0507, E0507.

Why it is wrong: Then `way_back` would have to move the positions out of a route that it has only borrowed.

#### Wrong: Moving the name out

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name,
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `route` is borrowed, so its `String` can't be moved into the new route. Clone it.

#### Wrong: Keeping the direction

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.start,
        end: route.end,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start == route.end
}
```

The app should reject it: 2 of 7 tests fail: “Way back swaps start and end”, “Way back twice is the same route”.

Why it is wrong: The start of the way back is the end of the original route.

#### Wrong: Comparing only `x`

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub name: String,
    pub start: Position,
    pub end: Position,
}

pub fn way_back(route: &Route) -> Route {
    Route {
        name: route.name.clone(),
        start: route.end,
        end: route.start,
    }
}

pub fn is_round_trip(route: &Route) -> bool {
    route.start.x == route.end.x
}
```

The app should reject it: 1 of 7 tests fails: “Is round trip compares start and end”.

Why it is wrong: Two positions with the same `x` can still have a different `y`.

### 7. Methods

*Lesson*

**`ticket` is a mutable variable of the type `Ticket`, which isn't `Copy`. Connect each method to what is true after you call it on `ticket`.**

- `fn price(&self) -> u32` goes to: `ticket` is the same as before
- `fn extend(&mut self, days: u32)` goes to: You can still use `ticket`, but its fields may have changed
- `fn into_owner(self) -> String` goes to: You can't use `ticket` any more

Why: A shared reference can only read, a mutable one can change the value, and plain `self` moves it into the method.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Write methods

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599).

#### Correct: Check for the end after each step

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
```

The app should accept it: all 8 tests pass.

#### Correct: Use the remainder

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current = (self.current + 1) % self.songs.len();
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Not starting over

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
```

The app should reject it: 3 of 8 tests fail: “Skip goes on when titles repeat”, “Skip starts over after the last song”, “Skip works for every length”.

Why it is wrong: After the last song, `current` is out of bounds, and `current_song` would panic.

#### Wrong: Starting over too early

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() - 1 {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
```

The app should reject it: 4 of 8 tests fail: “Skip goes on when titles repeat”, “Skip goes to the next song”, “Skip starts over after the last song”, “Skip works for every length”.

Why it is wrong: The last song is skipped every time.

#### Wrong: Reading through `&self` only

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
```

The app should reject it: it does not compile, with error E0594, E0594.

Why it is wrong: `skip` changes a field, so it needs `&mut self`.

#### Wrong: Cloning the songs

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs.clone()
    }
}
```

The app should reject it: 1 of 8 tests fails: “Into songs moves the original vec”.

Why it is wrong: The method owns the playlist, so it can return the `Vec` itself.

#### Wrong: Leaving out `self.`

```rs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &songs[current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
```

The app should reject it: it does not compile, with error E0425, E0425.

Why it is wrong: A method always has to say whose field it means.

### 9. Associated functions and new

*Lesson*

**A type has this function. How do you call it?**

```rust
impl Timer {
    fn start(minutes: u32) -> Self
}
```

- Correct: `Timer::start(5)`. *The function has no `self` parameter, so you call it on the type.*
- Wrong: `timer.start(5)`. *The dot needs a value in front of it, and the function has no `self` that could receive it.*
- Wrong: `Self::start(5)` in `main`. *`Self` only has a meaning inside an `impl` block. `main` is outside of it.*
- Wrong: `start(5)`. *The function belongs to the type, so you have to name the type.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Write a shopping basket

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A Vec of items

```rs
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}
```

The app should accept it: all 8 tests pass.

#### Correct: Store only the names and the total

```rs
pub struct Basket {
    names: Vec<String>,
    total: u32,
}

impl Basket {
    pub fn new() -> Self {
        Self { names: Vec::new(), total: 0 }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.names.push(name.to_string());
        self.total += price;
    }

    pub fn total(&self) -> u32 {
        self.total
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.names {
            if item == name {
                return true;
            }
        }
        false
    }
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Forgetting the older items

```rs
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum = item.price;
        }
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}
```

The app should reject it: 4 of 8 tests fail: “Contains only reads”, “Total adds up the prices”, “Total counts the same item twice”, “Total works for many items”.

Why it is wrong: `sum = item.price` replaces the sum in every iteration, so only the last price is left.

#### Wrong: Letting the last item decide

```rs
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        let mut found = false;
        for item in &self.items {
            found = item.name == name;
        }
        found
    }
}
```

The app should reject it: 2 of 8 tests fail: “Contains finds every item”, “Contains only reads”.

Why it is wrong: The loop goes on after it has found the name, and the next item replaces the answer.

#### Wrong: Moving the items out

```rs
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in self.items {
            sum += item.price;
        }
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `self` is only borrowed in `total`, so the loop can't take ownership of the `Vec`.

#### Wrong: Adding through `&self`

```rs
struct Item {
    name: String,
    price: u32,
}

pub struct Basket {
    items: Vec<Item>,
}

impl Basket {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&self, name: &str, price: u32) {
        self.items.push(Item { name: name.to_string(), price });
    }

    pub fn total(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price;
        }
        sum
    }

    pub fn contains(&self, name: &str) -> bool {
        for item in &self.items {
            if item.name == name {
                return true;
            }
        }
        false
    }
}
```

The app should reject it: it does not compile, with error E0596.

Why it is wrong: `add` changes the basket, so it needs `&mut self`.

### 11. Enums

*Lesson*

**`can_leave` has the parameter `status: Status`, and `boat` has a field `status` of the same type. `Status` is `Copy`. Which of these calls compile?**

- Correct: `can_leave(Status::Repair)`. *This is one of the variants, written with the name of the enum.*
- Correct: `can_leave(boat.status)`. *The field has the right type, and its value is copied.*
- Wrong: `can_leave("Repair")`. *A string isn't a `Status`, even if it has the same letters as a variant.*
- Wrong: `can_leave(Repair)`. *The name of the enum is missing: `Status::Repair`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 12. match

*Lesson*

**`size` has the type `Size`, an enum with the variants `Small`, `Medium` and `Large`. Which of these compile?**

- Correct: `match size { Size::Small => 1, _ => 2 }`. *`_` covers the other two variants.*
- Correct: `match size { Size::Large => 3, Size::Small | Size::Medium => 1 }`. *All three variants have an arm, and the order doesn't matter here.*
- Wrong: `match size { Size::Small => 1, Size::Large => 3 }`. *There is no arm for `Size::Medium`.*
- Wrong: `match size { Size::Small => 1, _ => "more" }`. *The value of one arm is an integer, and that of the other a string. They need the same type.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Match on a direction

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A `match` in every method

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    pub fn is_vertical(self) -> bool {
        match self {
            Direction::North | Direction::South => true,
            Direction::East | Direction::West => false,
        }
    }
}
```

The app should accept it: all 6 tests pass.

#### Correct: Two right turns for the opposite

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    pub fn opposite(self) -> Direction {
        self.turn_right().turn_right()
    }

    pub fn is_vertical(self) -> bool {
        match self {
            Direction::North | Direction::South => true,
            Direction::East | Direction::West => false,
        }
    }
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Leaving out an arm

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
        }
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    pub fn is_vertical(self) -> bool {
        match self {
            Direction::North | Direction::South => true,
            Direction::East | Direction::West => false,
        }
    }
}
```

The app should reject it: it does not compile, with error E0004.

Why it is wrong: The compiler names the variant that isn't covered.

#### Wrong: Leaving out the name of the enum

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    pub fn is_vertical(self) -> bool {
        match self {
            Direction::North | Direction::South => true,
            Direction::East | Direction::West => false,
        }
    }
}
```

The app should reject it: it does not compile, with error E0425.

Why it is wrong: `East` alone isn't known here. It has to be `Direction::East`.

#### Wrong: Leaving out `Copy`

```rs
#[derive(Debug, Clone, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    pub fn is_vertical(self) -> bool {
        match self {
            Direction::North | Direction::South => true,
            Direction::East | Direction::West => false,
        }
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0277, E0508, E0382, E0508, E0382).

Why it is wrong: Then every method uses up the direction.

#### Wrong: Turning left

```rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub fn turn_right(self) -> Direction {
        match self {
            Direction::North => Direction::West,
            Direction::East => Direction::North,
            Direction::South => Direction::East,
            Direction::West => Direction::South,
        }
    }

    pub fn opposite(self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::East => Direction::West,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
        }
    }

    pub fn is_vertical(self) -> bool {
        match self {
            Direction::North | Direction::South => true,
            Direction::East | Direction::West => false,
        }
    }
}
```

The app should reject it: 1 of 6 tests fails: “Turn right goes round the compass”.

Why it is wrong: From `North`, a turn to the right leads to `East`.

### 14. Variants with data

*Lesson*

**Connect each pattern to the variables that it creates.**

- `Load::Passengers(count)` goes to: `count`
- `Load::Passengers(_)` goes to: No variables
- `Load::Goods { name, .. }` goes to: `name`
- `Load::Goods { name, tonnes }` goes to: `name` and `tonnes`

Why: Every name in a pattern creates a variable. `_` and `..` leave something out, so they create none.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 15. An enum in memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 8 of 8, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
Empty
Goods { name: "sand", kg: 300 }
Passengers(12)
```

### 16. Match a borrowed value

*Lesson*

**Which type does `name` have in this method?**

```rust
fn title(&self) -> String {
    match self {
        Load::Goods { name, .. } => name.clone(),
        Load::Empty => String::new(),
    }
}
```

- Correct: `&String`. *`self` is a reference, so the variables in the pattern are references too. That is why the method has to clone the name to return it.*
- Wrong: `String`. *Then the `String` would move out of a value that the method has only borrowed.*
- Wrong: `&mut String`. *That would be the type with `&mut self`.*
- Wrong: `Load`. *`name` is the data inside the variant, not the whole value.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 17. Write an enum for tickets

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: One `match` for each method

```rs
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => (days * 2).min(100),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Changing the reference

```rs
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => (days * 2).min(100),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
```

The app should reject it: it does not compile, with error E0368.

Why it is wrong: `days` is a reference. Without the `*`, Rust would have to add an integer to the reference itself.

#### Wrong: Matching through `&self`

```rs
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => (days * 2).min(100),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
```

The app should reject it: it does not compile, with error E0594.

Why it is wrong: `extend` changes the ticket, so it needs `&mut self`.

#### Wrong: Leaving out the limit

```rs
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => days * 2,
        }
    }

    pub fn label(&self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
```

The app should reject it: 1 of 8 tests fails: “Price of a season ticket”.

Why it is wrong: A season ticket never costs more than 100.

#### Wrong: A pattern without all fields

```rs
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days } => (days * 2).min(100),
        }
    }

    pub fn label(&self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
```

The app should reject it: it does not compile, with error E0027.

Why it is wrong: If you don't list all fields, the pattern needs `..`.

#### Wrong: Taking the ticket

```rs
pub enum Ticket {
    Single,
    Group(u32),
    Season { owner: String, days: u32 },
}

impl Ticket {
    pub fn price(&self) -> u32 {
        match self {
            Ticket::Single => 5,
            Ticket::Group(size) => size * 4,
            Ticket::Season { days, .. } => (days * 2).min(100),
        }
    }

    pub fn label(self) -> String {
        match self {
            Ticket::Single => String::from("Single"),
            Ticket::Group(size) => format!("Group of {size}"),
            Ticket::Season { owner, days } => format!("{owner}, {days} days"),
        }
    }

    pub fn extend(&mut self, more: u32) {
        match self {
            Ticket::Season { days, .. } => *days += more,
            Ticket::Single | Ticket::Group(_) => {}
        }
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0382, E0382).

Why it is wrong: After `label`, the ticket would be gone.

### 18. Option

*Lesson*

**`first_even(&numbers)` returns an `Option<i32>`. Which of these compile?**

- Correct: `let n = first_even(&numbers);`. *`n` has the type `Option<i32>`.*
- Correct: `let n = match first_even(&numbers) { Some(n) => n, None => 0 };`. *Both arms have an `i32` as their value, so `n` is an `i32`.*
- Wrong: `let n: i32 = first_even(&numbers);`. *The types don't match. An `Option<i32>` isn't an `i32`.*
- Wrong: `let n = first_even(&numbers) * 2;`. *You can't calculate with an `Option`, because it might be `None`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 19. Return an Option

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Return as soon as the answer is known

```rs
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}
```

The app should accept it: all 10 tests pass.

#### Wrong: Returning the plain index

```rs
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return i;
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The return type is an `Option`, so the index has to be inside a `Some`.

#### Wrong: Finding the last one

```rs
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    let mut found = None;
    for i in 0..names.len() {
        if names[i] == name {
            found = Some(i);
        }
    }
    found
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}
```

The app should reject it: 1 of 10 tests fails: “Index of returns the first index”.

Why it is wrong: The loop goes on after it has found the name, so a later element replaces the index.

#### Wrong: Checking only for an empty list

```rs
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 1 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => line,
    }
}
```

The app should reject it: 1 of 10 tests fails: “Change needs two levels”.

Why it is wrong: With one level, the first is also the last. The result would be `Some(0)`.

#### Wrong: Slicing with the Option

```rs
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    &line[..line.find(',')]
}
```

The app should reject it: it does not compile, with error E0277.

Why it is wrong: `find` returns an `Option<usize>`, and a range needs the integer in it.

#### Wrong: Forgetting lines without a comma

```rs
pub fn index_of(names: &[String], name: &str) -> Option<usize> {
    for i in 0..names.len() {
        if names[i] == name {
            return Some(i);
        }
    }
    None
}

pub fn change(levels: &[i32]) -> Option<i32> {
    if levels.len() < 2 {
        return None;
    }
    Some(levels[levels.len() - 1] - levels[0])
}

pub fn boat_name(line: &str) -> &str {
    match line.find(',') {
        Some(end) => &line[..end],
        None => "",
    }
}
```

The app should reject it: 1 of 10 tests fails: “Boat name without a comma is the whole line”.

Why it is wrong: The task says that such a line is returned as a whole.

### 20. if let, unwrap_or and unwrap

*Lesson*

**`seat` is a variable of the type `Option<u32>`, and it is `None`. Connect each expression or statement to what happens.**

- `seat.unwrap_or(1)` goes to: The result is 1
- `seat.unwrap()` goes to: The program panics
- `if let Some(n) = seat { println!("{n}"); }` goes to: Nothing happens, and the program continues
- `seat + 1` goes to: The program doesn't compile

Why: Only `unwrap` and `expect` panic. The compiler doesn't let you calculate with the `Option` itself.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 21. Replace every unwrap

*Exercise*

If you change nothing: 5 of 7 tests fail: “Final price without a discount”, “Label for a missing item”, “Label only reads the shop”, “Label with a note”, “Label without a note”.

#### Correct: A `match` for the item, `if let` for the note

```rs
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}
```

The app should accept it: all 7 tests pass.

#### Correct: Append the note

```rs
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        if let Some(item) = self.find(name) {
            let mut text = format!("{name}: {}", item.final_price());
            if let Some(note) = &item.note {
                text.push_str(&format!(" ({note})"));
            }
            return text;
        }
        format!("{name}: not in stock")
    }
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Moving the note out

```rs
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `item` is borrowed, so the `String` can't move out of it. Match on a reference: `&item.note`.

#### Wrong: Using the wrong default

```rs
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(self.price)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let price = item.final_price();
                if let Some(note) = &item.note {
                    format!("{name}: {price} ({note})")
                } else {
                    format!("{name}: {price}")
                }
            }
            None => format!("{name}: not in stock"),
        }
    }
}
```

The app should reject it: 4 of 7 tests fail: “Final price without a discount”, “Label only reads the shop”, “Label with a note”, “Label without a note”.

Why it is wrong: Without a discount, the price stays the same. So the value to subtract is 0.

#### Wrong: An empty string for a missing note

```rs
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        match self.find(name) {
            Some(item) => {
                let note = item.note.clone().unwrap_or(String::new());
                format!("{name}: {} ({note})", item.final_price())
            }
            None => format!("{name}: not in stock"),
        }
    }
}
```

The app should reject it: 2 of 7 tests fail: “Label only reads the shop”, “Label without a note”.

Why it is wrong: Then the brackets are printed even without a note.

#### Wrong: Repairing only one function

```rs
pub struct Item {
    pub name: String,
    pub price: u32,
    pub discount: Option<u32>,
    pub note: Option<String>,
}

pub struct Shop {
    pub items: Vec<Item>,
}

impl Item {
    pub fn final_price(&self) -> u32 {
        self.price - self.discount.unwrap_or(0)
    }
}

impl Shop {
    pub fn find(&self, name: &str) -> Option<&Item> {
        for item in &self.items {
            if item.name == name {
                return Some(item);
            }
        }
        None
    }

    pub fn label(&self, name: &str) -> String {
        let item = self.find(name).unwrap();
        let price = item.final_price();
        let note = item.note.clone().unwrap();
        format!("{name}: {price} ({note})")
    }
}
```

The app should reject it: 3 of 7 tests fail: “Label for a missing item”, “Label only reads the shop”, “Label without a note”.

Why it is wrong: `label` still panics if there is no such item.

### 22. Take a value out of an Option

*Lesson*

**What does this print?**

```rust
let mut boat = Some(String::from("Alma"));
let first = boat.take();
let second = boat.take();
println!("{first:?} {second:?}");
```

- Correct: `Some("Alma") None`. *The first `take` leaves `None` in `boat`, and the second one takes that.*
- Wrong: `Some("Alma") Some("Alma")`. *`take` doesn't clone. The `String` has moved into `first`.*
- Wrong: Nothing, because the second line with `take` panics. *`take` never panics. For `None`, it returns `None`.*
- Wrong: Nothing, because `boat` has been moved. *`take` only borrows `boat`, as a mutable reference. After the call, `boat` is still valid.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 23. Write a locker for one item

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A field with an `Option<String>`

```rs
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Moving the field out

```rs
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `self` is only borrowed. `take` moves the value out and leaves `None`.

#### Wrong: Cloning the item

```rs
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.clone()
    }
}
```

The app should reject it: 2 of 6 tests fail: “Put and take out move the original string”, “Take out empties the locker”.

Why it is wrong: The locker is still full afterwards.

#### Wrong: Replacing the item

```rs
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}
```

The app should reject it: 2 of 6 tests fail: “Put and take out move the original string”, “Put into a full locker returns the new item”.

Why it is wrong: If the locker is full, the item inside has to stay there. Here it is dropped.

#### Wrong: Losing the new item

```rs
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return None;
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match &self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}
```

The app should reject it: 2 of 6 tests fail: “Put and take out move the original string”, “Put into a full locker returns the new item”.

Why it is wrong: The caller gave the item away and needs it back.

#### Wrong: Matching without a reference

```rs
pub struct Locker {
    item: Option<String>,
}

impl Locker {
    pub fn new() -> Self {
        Self { item: None }
    }

    pub fn put(&mut self, item: String) -> Option<String> {
        if self.item.is_some() {
            return Some(item);
        }
        self.item = Some(item);
        None
    }

    pub fn describe(&self) -> String {
        match self.item {
            Some(item) => format!("Inside: {item}"),
            None => String::from("The locker is empty."),
        }
    }

    pub fn take_out(&mut self) -> Option<String> {
        self.item.take()
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: The `String` would move out of a locker that is only borrowed.

### 24. Make invalid states impossible

*Lesson*

**A shop stores three `bool` fields for each order: `paid`, `shipped` and `cancelled`. Orders are only shipped after they were paid, and shipped orders can't be cancelled. Which combinations must never happen?**

- Correct: `shipped` is `true`, and `paid` is `false`. *Only a paid order can be shipped. But nothing in the struct prevents this.*
- Correct: `shipped` and `cancelled` are both `true`. *A shipped order can't be cancelled, and the struct doesn't prevent this either.*
- Wrong: `paid` and `cancelled` are both `true`. *The customer can pay and then cancel before the order is shipped.*
- Wrong: All three are `false`. *That is a new order, which isn't paid yet.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 25. An order without invalid states

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0223, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599, E0599).

#### Correct: One arm for what changes, `other` for the rest

```rs
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped as {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
```

The app should accept it: all 8 tests pass.

#### Correct: List every variant

```rs
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            Order::Paid => Order::Paid,
            Order::Shipped { tracking } => Order::Shipped { tracking },
            Order::Cancelled => Order::Cancelled,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Open => Order::Open,
            Order::Paid => Order::Shipped { tracking },
            Order::Shipped { tracking } => Order::Shipped { tracking },
            Order::Cancelled => Order::Cancelled,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            Order::Shipped { tracking } => Order::Shipped { tracking },
            Order::Cancelled => Order::Cancelled,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped as {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Shipping an open order

```rs
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped as {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
```

The app should reject it: 2 of 8 tests fail: “Ship leaves other orders alone”, “Status after several steps”.

Why it is wrong: Only a paid order can be shipped.

#### Wrong: Cancelling everything

```rs
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        Order::Cancelled
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped as {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
```

The app should reject it: 2 of 8 tests fail: “Cancel leaves other orders alone”, “Status after several steps”.

Why it is wrong: A shipped order can't be cancelled any more.

#### Wrong: Leaving out the arm for the others

```rs
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped { tracking },
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped as {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
```

The app should reject it: it does not compile, with error E0004.

Why it is wrong: The compiler wants an arm for every variant, even if nothing changes.

#### Wrong: Leaving out the number

```rs
#[derive(Debug, PartialEq)]
pub enum Order {
    Open,
    Paid,
    Shipped { tracking: String },
    Cancelled,
}

impl Order {
    pub fn pay(self) -> Order {
        match self {
            Order::Open => Order::Paid,
            other => other,
        }
    }

    pub fn ship(self, tracking: String) -> Order {
        match self {
            Order::Paid => Order::Shipped {},
            other => other,
        }
    }

    pub fn cancel(self) -> Order {
        match self {
            Order::Open | Order::Paid => Order::Cancelled,
            other => other,
        }
    }

    pub fn status(&self) -> String {
        match self {
            Order::Open => String::from("open"),
            Order::Paid => String::from("paid"),
            Order::Shipped { tracking } => format!("shipped as {tracking}"),
            Order::Cancelled => String::from("cancelled"),
        }
    }
}
```

The app should reject it: it does not compile, with error E0063.

Why it is wrong: The variant `Shipped` can't exist without its field.

### 26. Quiz: structs and enums

*Quiz*

The pass mark is 8 of 10. Get more than 2 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **`Boat` is a struct with an `impl` block. Connect each piece of code to what it is.**
   
   - `Boat { name, seats }` goes to: An instance
   - `boat.seats` goes to: A field
   - `fn describe(&self) -> String` goes to: A method
   - `fn new(name: &str) -> Self` goes to: An associated function, called on the type
   
   Why: You call a method on a value, with a dot. A function without `self` is called on the type, with `::`.

2. **A method `rename` replaces the `name` of a `Boat`. The caller still needs the boat afterwards. Which signature fits?**
   
   - Correct: `fn rename(&mut self, name: String)`. *The method changes the caller's boat, and the caller keeps it.*
   - Wrong: `fn rename(&self, name: String)`. *Through a shared reference, the method can't change a field.*
   - Wrong: `fn rename(self, name: String)`. *The boat would move into the method, and it would be dropped at the end.*
   - Wrong: `fn rename(name: String)`. *Without `self`, the function doesn't know which boat it should change.*

3. **What happens in the last line?**
   
   ```rust
   #[derive(Clone)]
   struct Size {
       width: u32,
       height: u32,
   }
   
   let small = Size { width: 2, height: 3 };
   let other = small;
   println!("{} {}", small.width, other.height);
   ```
   
   - Correct: It is a compiler error, because `small` has been moved. *The struct derives only `Clone`. Without `Copy`, the assignment moves it.*
   - Wrong: It prints `2 3`, because `u32` is `Copy`. *The fields are `Copy`, but the struct is only `Copy` if you derive that.*
   - Wrong: It prints `2 3`, because `Clone` copies the struct. *`Clone` only adds the method `clone`. You would have to call it.*
   - Wrong: It is a compiler error, because `Debug` is missing. *The line prints two integers, not the struct.*

4. **`Load` has the variants `Empty`, `Passengers(u32)` and `Goods { name: String, tonnes: u32 }`. Which `match` on a `load` of this type compiles?**
   
   - Correct: `match load { Load::Passengers(n) => n, Load::Empty | Load::Goods { .. } => 0 }`. *All three variants are covered, and `..` leaves out both fields.*
   - Correct: `match load { Load::Goods { tonnes, .. } => tonnes, _ => 0 }`. *`_` covers the other two variants.*
   - Wrong: `match load { Load::Passengers(n) => n, Load::Goods { tonnes, .. } => tonnes }`. *There is no arm for `Load::Empty`.*
   - Wrong: `match load { Load::Goods { tonnes } => tonnes, _ => 0 }`. *The pattern doesn't list `name`, so it needs `..`.*

5. **A variable `load` contains `Load::Empty`. How much memory does it take on the stack, compared with `Load::Goods { name, tonnes }`?**
   
   - Correct: The same amount. *Every `Load` has room for the largest variant. So another variant can be stored in the same place.*
   - Wrong: None, because `Empty` has no data. *The value still stores which variant it is, and the room for the other variants is there too.*
   - Wrong: Only as much as it takes to store the variant. *All values of a type have the same size on the stack.*
   - Wrong: The same amount, and also an empty buffer on the heap. *Only the `String` in `Goods` owns memory on the heap.*

6. **In a method with `&mut self`, there is this arm. What does `*` do?**
   
   ```rust
   Load::Passengers(count) => *count += 1,
   ```
   
   - Correct: It follows the reference, so the integer inside `self` changes. *`count` is a `&mut u32`, because `self` is a mutable reference.*
   - Wrong: It copies the integer, and only the copy changes. *`*count += 1` changes the integer that the reference points to.*
   - Wrong: It moves the integer out of `self`. *Nothing moves. The integer stays inside the variant.*
   - Wrong: Nothing, you could leave it out. *Then you would try to add 1 to the reference itself, which is a compiler error.*

7. **`seat` is a mutable variable of the type `Option<u32>`, and it is `Some(7)`. Connect each expression to its result, and to what `seat` is afterwards.**
   
   - `seat.unwrap_or(1)` goes to: `7`, and `seat` is still `Some(7)`
   - `seat.is_some()` goes to: `true`, and `seat` is still `Some(7)`
   - `seat.take()` goes to: `Some(7)`, and `seat` is `None`
   
   Why: `unwrap_or` needs its second value only for `None`. An `Option<u32>` is `Copy`, so `unwrap_or` doesn't use it up. Only `take` changes the variable.

8. **A lamp is either off, or on with a brightness from 1 to 100. Which type fits best?**
   
   - Correct: `enum Lamp { Off, On { brightness: u32 } }`. *A lamp that is off has no brightness. Only a brightness outside of 1 to 100 is still possible.*
   - Wrong: `struct Lamp { on: bool, brightness: u32 }`. *A lamp could be off and have a brightness of 80.*
   - Wrong: `struct Lamp { on: bool, off: bool, brightness: u32 }`. *A lamp could be on and off at the same time.*
   - Wrong: `struct Lamp { state: String, brightness: u32 }`. *The string could be anything, even with a typo.*

9. **From “Borrowing”: `boat` is a mutable variable, and its type is a struct. Does this compile?**
   
   ```rust
   let view = &boat;
   boat.seats += 1; // changes another field
   println!("{}", view.name);
   ```
   
   - Correct: No, because `view` borrows the whole boat and is still used later. *While a shared reference is in use, the value can't change. That includes all its fields.*
   - Wrong: No, because a struct can't change any more once it has been borrowed. *A borrow ends after the last use of the reference. After the `println!`, you could change the field.*
   - Wrong: Yes, because `view` only reads `name`. *`view` is a reference to the whole struct, so the borrow covers every field.*
   - Wrong: Yes, because `boat` is `mut`. *`mut` is necessary, but it doesn't allow a change while the boat is borrowed.*

10. **From “Slices and strings”: a struct has the field `songs: Vec<String>`. Which return type lets a method with `&self` return the first two songs without a copy?**
   
   - Correct: `&[String]`. *A slice points to the elements in the `Vec`, so nothing is copied.*
   - Wrong: `[String; 2]`. *The array would own two strings, so they would have to be cloned.*
   - Wrong: `Vec<String>`. *A new `Vec` would need its own strings.*
   - Wrong: `&String`. *This is a reference to a single string.*

## Collections

### 1. Vec methods: first, last, insert and contains

*Lesson*

**`depths` is a mutable `Vec<i32>` with the elements `[4, 7, 9]`. Connect each line to its effect. Start with the same `Vec` each time.**

- `depths.first()` goes to: Returns `Some(4)`, and `depths` stays the same
- `depths.remove(0)` goes to: Returns `4`, and `depths` is now `[7, 9]`
- `depths.pop()` goes to: Returns `Some(9)`, and `depths` is now `[4, 7]`
- `depths.insert(0, 2)` goes to: Returns nothing, and `depths` is now `[2, 4, 7, 9]`

Why: `first` returns a reference and leaves the element in the `Vec`. `pop` and `remove` take an element out. For an empty `Vec`, `pop` returns `None`, but `remove` panics.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Sort a Vec

*Lesson*

**`depths` is a mutable `Vec<i32>` with the elements `[9, 4, 7]`. Which of these print `[4, 7, 9]`?**

- Correct: `depths.sort(); println!("{depths:?}");`. *`sort` changes `depths` itself.*
- Correct: `let mut copy = depths.to_vec(); copy.sort(); println!("{copy:?}");`. *The copy is sorted, and `depths` keeps its order.*
- Wrong: `depths.to_vec().sort(); println!("{depths:?}");`. *This sorts a copy and drops it. `depths` keeps its order.*
- Wrong: `let sorted = depths.sort(); println!("{sorted:?}");`. *`sort` returns `()`, so this prints `()`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. Sort, search and insert

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Sort a copy, search before adding

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(&number) {
        return false;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}
```

The app should accept it: all 11 tests pass.

#### Wrong: Sort the slice itself

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    levels.sort();
    Some(levels[(levels.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(&number) {
        return false;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}
```

The app should reject it: it does not compile, with error E0596.

Why it is wrong: `levels` is a shared reference, and `sort` has to change the elements.

#### Wrong: No check for an empty list

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(&number) {
        return false;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}
```

The app should reject it: 1 of 11 tests fails: “Median without levels”.

Why it is wrong: For an empty list, `sorted.len() - 1` would be less than 0, so the program panics.

#### Wrong: The higher of the two

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[sorted.len() / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(&number) {
        return false;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}
```

The app should reject it: 3 of 11 tests fail: “Median is the level in the middle”, “Median leaves the list as it is”, “Median works for every length”.

Why it is wrong: For 4 levels, `sorted.len() / 2` is 2. The lower one of the two in the middle has the index 1.

#### Wrong: Add the number without a search

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}
```

The app should reject it: 2 of 11 tests fail: “Join queue refuses a number that is there”, “Join queue works with a long queue”.

Why it is wrong: A number that is already waiting must not get a second place.

#### Wrong: Search without a reference

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(number) {
        return false;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `contains` takes a reference to the value that it compares.

#### Wrong: Unwrap the last number

```rs
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(&number) {
        return false;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().unwrap() + 1
}
```

The app should reject it: 1 of 11 tests fails: “Next number starts with 1”.

Why it is wrong: Before the first ticket, there is no last number, and `unwrap` panics.

#### Question after finishing

**Suppose `median` had the signature `fn median(mut levels: Vec<i32>) -> Option<i32>`. What would be different?**

- Correct: The function could sort `levels` directly, but the caller would lose the `Vec` or have to clone it. *The `Vec` moves into the function. If the caller doesn't need it any more, this saves a copy.*
- Wrong: The caller's `Vec` would be sorted afterwards. *The caller doesn't have the `Vec` any more. It was moved into the function.*
- Wrong: Nothing, because `sort` always makes a copy. *`sort` changes the elements in place.*
- Wrong: It wouldn't compile, because a parameter can't be `mut`. *A parameter can be `mut`, like any other variable.*

### 4. A Vec of Strings in memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 8 of 8, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
Alma
Cleo
```

### 5. iter, iter_mut and enumerate

*Lesson*

**`boats` is a mutable `Vec<Boat>`. Connect the start of each loop to the type of `boat`.**

- `for boat in boats.iter()` goes to: `&Boat`
- `for boat in &mut boats` goes to: `&mut Boat`
- `for boat in boats` goes to: `Boat`
- `for boat in boats.iter().enumerate()` goes to: `(usize, &Boat)`

Why: `iter` and `&` borrow, `iter_mut` and `&mut` borrow mutably, and `boats` alone moves the `Vec` into the loop. Without a tuple pattern, `boat` is the whole tuple from `enumerate`.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Write one loop of each kind

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: iter, iter_mut and a loop by value

```rs
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Number through a shared reference

```rs
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}
```

The app should reject it: it does not compile, with error E0594.

Why it is wrong: `iter` gives you shared references, and you can't change a ticket through them. `iter_mut` gives you mutable ones.

#### Wrong: Move the name out of a borrowed ticket

```rs
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in &tickets {
        names.push(ticket.name);
    }
    names
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `for ticket in &tickets` only borrows each ticket. The loop has to own the tickets to move the names.

#### Wrong: Clone the names

```rs
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in &tickets {
        names.push(ticket.name.clone());
    }
    names
}
```

The app should reject it: 1 of 8 tests fails: “Into names moves the names”.

Why it is wrong: The result is right, but every name is copied, and the originals are dropped.

#### Wrong: Tickets from 0

```rs
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}
```

The app should reject it: 3 of 8 tests fail: “Number tickets counts from 1”, “Number tickets replaces old numbers”, “Number tickets works for every length”.

Why it is wrong: The index of the first ticket is 0, but its number should be 1.

#### Wrong: Return the levels

```rs
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (_, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(*level as usize);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}
```

The app should reject it: 2 of 8 tests fail: “Days above returns the indexes”, “Days above works for long lists”.

Why it is wrong: The result should contain the days, and the day is the index.

### 7. HashMap

*Lesson*

**What does this program print?**

```rust
let mut seats = HashMap::new();
seats.insert("Alma", 4);
seats.insert("Bo", 12);
seats.insert("Alma", 6);
println!("{} {:?}", seats.len(), seats.get("Alma"));
```

- Correct: `2 Some(6)`. *The third `insert` replaces the value for `Alma`, so there are still two entries.*
- Wrong: `3 Some(4)`. *A key can be in the map only once. The third `insert` replaces the 4.*
- Wrong: `3 Some(6)`. *The value is right, but replacing it doesn't add an entry.*
- Wrong: `2 Some(4)`. *The number of entries is right, but `insert` replaces the old value.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Write a berth list

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A HashMap from names to berths

```rs
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}
```

The app should accept it: all 10 tests pass.

#### Wrong: The use line is missing

```rs
pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}
```

The app should reject it: it does not compile, with error E0425, E0433.

Why it is wrong: `HashMap` has to be imported from `std::collections`.

#### Wrong: Return the reference

```rs
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name)
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `get` returns a reference to the value in the map, but `berth_of` has to return the number.

#### Wrong: Return the new berth

```rs
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth);
        self.berths.get(name).copied()
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}
```

The app should reject it: 6 of 10 tests fail: “Arrive again moves the boat”, “Arrive lets boats share a berth”, “Arrive stores the berth”, “Harbours work with many boats”, “Leave after the boat moved”, “Leave and come back”.

Why it is wrong: After `insert`, the map contains only the new berth. The old one is what `insert` returns.

#### Wrong: Index the map

```rs
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        Some(self.berths[name])
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name).is_some()
    }
}
```

The app should reject it: 6 of 10 tests fail: “Arrive stores the berth”, “Harbours work with many boats”, “Leave after the boat moved”, “Leave keeps the others at the same berth”, “Leave removes only this boat”, “New harbour is empty”.

Why it is wrong: `self.berths[name]` panics if the boat isn't in the harbour.

#### Wrong: Always return true

```rs
use std::collections::HashMap;

pub struct Harbour {
    berths: HashMap<String, u32>,
}

impl Harbour {
    pub fn new() -> Self {
        Self { berths: HashMap::new() }
    }

    pub fn arrive(&mut self, name: &str, berth: u32) -> Option<u32> {
        self.berths.insert(name.to_string(), berth)
    }

    pub fn berth_of(&self, name: &str) -> Option<u32> {
        self.berths.get(name).copied()
    }

    pub fn leave(&mut self, name: &str) -> bool {
        self.berths.remove(name);
        true
    }
}
```

The app should reject it: 3 of 10 tests fail: “Leave after the boat moved”, “Leave of an unknown boat”, “Leave removes only this boat”.

Why it is wrong: `leave` should say whether the boat was there.

### 9. Loop over a HashMap

*Lesson*

**A `HashMap` has three entries. What can you rely on when you loop over it and print each entry?**

- Correct: Each entry is printed exactly once. *The loop goes through all entries, whatever their order is.*
- Wrong: The entries are in the order in which you inserted them. *The map doesn't store that order. The place of an entry follows from its key.*
- Wrong: The entries are sorted by key. *The hashes decide the order, and they have nothing to do with the alphabet.*
- Wrong: The order is the same every time you run the program. *The hashes also depend on a random number, so the order usually changes.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. List the entries of a HashMap in order

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Collect, then sort

```rs
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Forget to sort

```rs
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}
```

The app should reject it: 2 of 5 tests fail: “Frequent and rarest first work with many words”, “Frequent returns sorted words”.

Why it is wrong: The words come out of the map in an unspecified order, which can be different in every run.

#### Wrong: More than, not at least

```rs
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count > least {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}
```

The app should reject it: 2 of 5 tests fail: “Frequent and rarest first work with many words”, “Frequent returns sorted words”.

Why it is wrong: A word that appears exactly `least` times belongs to the result.

#### Wrong: Compare a reference with a number

```rs
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if count >= least {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `count` is a `&u32`, and `least` is a `u32`. `*count` is the number.

#### Wrong: Move the word out of the map

```rs
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(*word);
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: The map is only borrowed, so its strings have to stay where they are.

#### Wrong: The most frequent first

```rs
use std::collections::HashMap;

pub fn frequent(counts: &HashMap<String, u32>, least: u32) -> Vec<String> {
    let mut words = Vec::new();
    for (word, count) in counts {
        if *count >= least {
            words.push(word.clone());
        }
    }
    words.sort();
    words
}

pub fn rarest_first(counts: &HashMap<String, u32>) -> Vec<(u32, String)> {
    let mut list = Vec::new();
    for (word, count) in counts {
        list.push((*count, word.clone()));
    }
    list.sort();
    list.reverse();
    list
}
```

The app should reject it: 3 of 5 tests fail: “Frequent and rarest first work with many words”, “Rarest first sorts by count and word”, “Rarest first with small maps”.

Why it is wrong: The list should start with the smallest count.

### 11. Change a value in a HashMap

*Lesson*

**`seats` is a mutable `HashMap<String, u32>` that contains `Alma`. Which of these increase the value for `Alma` by 1?**

- Correct: `if let Some(n) = seats.get_mut("Alma") { *n += 1; }`. *`n` is a mutable reference to the value in the map.*
- Correct: `let n = seats["Alma"]; seats.insert(String::from("Alma"), n + 1);`. *A `u32` is copied, so nothing is borrowed. `insert` replaces the old value.*
- Wrong: `if let Some(n) = seats.get("Alma") { *n += 1; }`. *`n` is a shared reference, so this doesn't compile.*
- Wrong: `seats["Alma"] += 1;`. *With `[]`, you can only read a value of a `HashMap`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 12. Change the entries of a HashMap

*Exercise*

If you change nothing: it does not compile, with error E0502.

#### Correct: Move the crew out with remove

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}
```

The app should accept it: all 9 tests pass.

#### Wrong: Clone the crew first

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.get(old).cloned() {
        crews.remove(old);
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}
```

The app should reject it: 1 of 9 tests fails: “Rename does not clone the crew”.

Why it is wrong: It compiles, but it copies every name of the crew and then drops the originals.

#### Wrong: Borrow the crew mutably

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.get_mut(old) {
        crews.insert(new.to_string(), crew.clone());
        crews.remove(old);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}
```

The app should reject it: it does not compile, with error E0499.

Why it is wrong: `get_mut` borrows the map just as `get` does. `insert` needs a second mutable borrow while `crew` is still in use.

#### Wrong: Overwrite the other boat

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        if *left >= amount {
            *left -= amount;
            return true;
        }
    }
    false
}
```

The app should reject it: 1 of 9 tests fails: “Rename to a name that is taken changes nothing”.

Why it is wrong: If the new name is taken, `insert` replaces the crew of that boat.

#### Wrong: Change a copy of the number

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    let mut left = stock.get(name).copied().unwrap_or(0);
    if left < amount {
        return false;
    }
    left -= amount;
    println!("{left} left");
    true
}
```

The app should reject it: 3 of 9 tests fail: “Sell all of an item”, “Sell reduces the stock”, “Sell several times”.

Why it is wrong: `copied` gives you a number of your own. The number in the map stays the same.

#### Wrong: Use entry for an item that may be unknown

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    let left = stock.entry(name.to_string()).or_insert(0);
    if *left < amount {
        return false;
    }
    *left -= amount;
    true
}
```

The app should reject it: 1 of 9 tests fails: “Sell an unknown item changes nothing”.

Why it is wrong: `entry` with `or_insert(0)` adds the item to the map, but nothing should change.

#### Wrong: Subtract without a comparison

```rs
use std::collections::HashMap;

pub fn rename(
    crews: &mut HashMap<String, Vec<String>>,
    old: &str,
    new: &str,
) -> bool {
    if crews.contains_key(new) {
        return false;
    }
    if let Some(crew) = crews.remove(old) {
        crews.insert(new.to_string(), crew);
        return true;
    }
    false
}

pub fn sell(stock: &mut HashMap<String, u32>, name: &str, amount: u32) -> bool {
    if let Some(left) = stock.get_mut(name) {
        *left -= amount;
        return true;
    }
    false
}
```

The app should reject it: 3 of 9 tests fail: “Sell all of an item”, “Sell several times”, “Sell too many changes nothing”.

Why it is wrong: A `u32` can't be negative, so the program panics if there aren't enough pieces.

#### Question after finishing

**`crews.remove(old)` also uses the map. Why can `insert` follow it, while `crew` is still needed?**

- Correct: `remove` returns the `Vec` itself, so `crew` doesn't refer to anything in the map. *The borrow for the call to `remove` ends when it returns. After that, `crew` owns the list.*
- Wrong: `remove` returns a clone of the `Vec`. *Nothing is cloned. The `Vec` moves out of the map.*
- Wrong: The entry is gone, so the compiler knows that `insert` needs no more room. *The compiler doesn't know how much room there is. It only checks the borrows.*
- Wrong: `remove` returns a mutable reference. *A reference into the map would still borrow it, and the entry is gone anyway.*

### 13. entry: insert or update

*Lesson*

**What does this program print?**

```rust
let mut stock = HashMap::new();
stock.insert("rope", 5);
*stock.entry("rope").or_insert(0) += 2;
*stock.entry("lamp").or_insert(1) += 2;
println!("{:?} {:?}", stock.get("rope"), stock.get("lamp"));
```

- Correct: `Some(7) Some(3)`. *`rope` is already there, so `or_insert(0)` leaves the 5 as it is. `lamp` is new, so it starts with 1.*
- Wrong: `Some(2) Some(3)`. *`or_insert` never replaces a value. It only inserts one if the key is new.*
- Wrong: `Some(7) Some(2)`. *`lamp` starts with the value in `or_insert`, which is 1, and then 2 is added.*
- Wrong: `Some(5) Some(1)`. *`*... += 2` changes the value in the map, because `or_insert` returns a mutable reference to it.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 14. Count and group with entry

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: entry in both loops

```rs
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Forget the star

```rs
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}
```

The app should reject it: it does not compile, with error E0368.

Why it is wrong: `or_insert` returns a reference to the count. You can't add a number to the reference.

#### Wrong: Start with 1 and add 1

```rs
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(1) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}
```

The app should reject it: 4 of 8 tests fail: “Count words counts every word”, “Count words leaves words as they are”, “Count words with spaces and newlines”, “Count words works for long texts”.

Why it is wrong: A new word gets the value from `or_insert`, and then 1 is added. So it has to start with 0.

#### Wrong: Insert in every iteration

```rs
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        counts.insert(word.to_string(), 1);
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}
```

The app should reject it: 4 of 8 tests fail: “Count words counts every word”, “Count words leaves words as they are”, “Count words with spaces and newlines”, “Count words works for long texts”.

Why it is wrong: `insert` replaces the old value, so every count stays 1.

#### Wrong: Split at every space

```rs
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split(' ') {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.entry(name.len()).or_insert(Vec::new()).push(name.clone());
    }
    groups
}
```

The app should reject it: 2 of 8 tests fail: “Count words with spaces and newlines”, “Count words works for long texts”.

Why it is wrong: `split(' ')` also returns empty strings, and it doesn't cut at newlines.

#### Wrong: Replace the group

```rs
use std::collections::HashMap;

pub fn count_words(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn by_length(names: &[String]) -> HashMap<usize, Vec<String>> {
    let mut groups = HashMap::new();
    for name in names {
        groups.insert(name.len(), vec![name.clone()]);
    }
    groups
}
```

The app should reject it: 4 of 8 tests fail: “By length counts bytes”, “By length groups the names”, “By length keeps the order and repeats”, “By length works for long lists”.

Why it is wrong: `insert` replaces the list, so only the last name of each length is left.

### 15. HashSet

*Lesson*

**`seen` is an empty `HashSet`. What does this print?**

```rust
for number in [4, 7, 4, 4] {
    if seen.insert(number) {
        println!("{number}");
    }
}
```

- Correct: `4` and `7`. *`insert` returns `true` only the first time that a number is inserted.*
- Wrong: `4` and `4`. *For the second and the third 4, `insert` returns `false`.*
- Wrong: `4`, `7`, `4` and `4`. *`insert` returns a `bool`, and it is `false` for a number that is already there.*
- Wrong: The two lines `4` and `7`, but their order is unspecified. *The loop goes through the array, which has a fixed order. Only a loop over the set itself has an unspecified order.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 16. Find repeats with a HashSet

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Let the set decide

```rs
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}
```

The app should accept it: all 8 tests pass.

#### Wrong: The first number with a repeat

```rs
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    for (i, number) in numbers.iter().enumerate() {
        if numbers[i + 1..].contains(number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}
```

The app should reject it: 1 of 8 tests fails: “First repeat finds the first repeat”.

Why it is wrong: The task asks where the first repeat appears. In `[4, 7, 9, 7, 4]`, the second 7 comes before the second 4.

#### Wrong: Mix up `true` and `false`

```rs
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}
```

The app should reject it: 3 of 8 tests fail: “First repeat finds the first repeat”, “First repeat without a repeat”, “First repeat works for long lists”.

Why it is wrong: `insert` returns `true` if the number is new, so a repeat is a `false`.

#### Wrong: Position without Hash and Eq

```rs
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
    }
    positions
}
```

The app should reject it: it does not compile, with error E0277, E0277.

Why it is wrong: A `HashSet` has to calculate the hash of each value and compare values.

#### Wrong: Forget the start

```rs
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
        positions.insert(Position { x, y });
    }
    positions
}
```

The app should reject it: 4 of 8 tests fail: “Visited contains the start”, “Visited goes in every direction”, “Visited tells x from y”, “Visited works for long paths”.

Why it is wrong: The robot is at the start before its first step, so this position counts too.

#### Wrong: Only the last position

```rs
use std::collections::HashSet;

pub fn first_repeat(numbers: &[u32]) -> Option<u32> {
    let mut seen = HashSet::new();
    for number in numbers {
        if !seen.insert(*number) {
            return Some(*number);
        }
    }
    None
}

#[derive(PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

pub fn visited(path: &str) -> HashSet<Position> {
    let mut positions = HashSet::new();
    let mut x = 0;
    let mut y = 0;
    positions.insert(Position { x, y });
    for step in path.chars() {
        match step {
            'N' => y += 1,
            'S' => y -= 1,
            'E' => x += 1,
            _ => x -= 1,
        }
    }
    positions.insert(Position { x, y });
    positions
}
```

The app should reject it: 4 of 8 tests fail: “Visited counts each position once”, “Visited goes in every direction”, “Visited tells x from y”, “Visited works for long paths”.

Why it is wrong: The robot visits a new position after each step, so `insert` belongs inside the loop.

### 17. VecDeque and while let

*Lesson*

**What does this program print?**

```rust
let mut queue = VecDeque::from(vec!["Ada", "Bo", "Cy"]);
if let Some(name) = queue.pop_front() {
    queue.push_back(name);
}
println!("{queue:?}");
```

- Correct: `["Bo", "Cy", "Ada"]`. *`pop_front` removes the first name, and `push_back` appends it at the end.*
- Wrong: `["Ada", "Bo", "Cy"]`. *That would be the result of `push_front`. `push_back` appends at the end.*
- Wrong: `["Bo", "Cy"]`. *`Ada` joins the queue again at the end.*
- Wrong: `["Cy", "Ada", "Bo"]`. *`pop_front` removes the first element, not the last one.*

**Suppose the last program starts with `VecDeque::from(vec![2, 1])`. How often does the block of the `while let` run?**

- Correct: 3 times. *The 2 joins the queue again as a 1. So the loop takes out 2, 1 and 1.*
- Wrong: 2 times. *The queue starts with two numbers, but the 2 joins it again as a 1.*
- Wrong: 4 times. *After the last 1, the queue is empty. `pop_front` is called a fourth time, but it returns `None`, and the block doesn't run.*
- Wrong: Without end, because the queue grows during the loop. *Only a number larger than 1 joins again, and it gets smaller each time. So the queue is empty at some point.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 18. Run a printer queue

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: while let with pop_front

```rs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Loop with for

```rs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    for job in &mut jobs {
        if job.pages > per_turn {
            jobs.push_back(Job { name: job.name.clone(), pages: job.pages - per_turn });
        } else {
            finished.push(job.name.clone());
        }
    }
    finished
}
```

The app should reject it: it does not compile, with error E0499.

Why it is wrong: `for` borrows the queue until the loop ends, so nothing can be added to it.

#### Wrong: Subtract first

```rs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        job.pages -= per_turn;
        if job.pages > 0 {
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}
```

The app should reject it: 6 of 7 tests fail: “Finish order agrees with counting the turns”, “Finish order sends long jobs to the back”, “Finish order when every job is short”, “Finish order when the pages fit exactly”, “Finish order with one job or none”, “Finish order with repeated names”.

Why it is wrong: If a job has fewer pages than `per_turn`, the result would be negative, and a `u32` can't be.

#### Wrong: An exact fit goes to the back

```rs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages >= per_turn {
            job.pages -= per_turn;
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}
```

The app should reject it: 2 of 7 tests fail: “Finish order agrees with counting the turns”, “Finish order when the pages fit exactly”.

Why it is wrong: A job with exactly `per_turn` pages is finished in this turn. With 0 pages left, it must not wait again.

#### Wrong: Back to the front

```rs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_front() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_front(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}
```

The app should reject it: 5 of 7 tests fail: “Finish order agrees with counting the turns”, “Finish order sends long jobs to the back”, “Finish order when the pages fit exactly”, “Finish order with large numbers”, “Finish order with repeated names”.

Why it is wrong: Then the same job continues until it is finished, and the others wait.

#### Wrong: Pop from the back

```rs
use std::collections::VecDeque;

pub struct Job {
    pub name: String,
    pub pages: u32,
}

pub fn finish_order(mut jobs: VecDeque<Job>, per_turn: u32) -> Vec<String> {
    let mut finished = Vec::new();
    while let Some(mut job) = jobs.pop_back() {
        if job.pages > per_turn {
            job.pages -= per_turn;
            jobs.push_back(job);
        } else {
            finished.push(job.name);
        }
    }
    finished
}
```

The app should reject it: 5 of 7 tests fail: “Finish order agrees with counting the turns”, “Finish order sends long jobs to the back”, “Finish order when every job is short”, “Finish order when the pages fit exactly”, “Finish order with repeated names”.

Why it is wrong: `pop_back` takes the job that joined last.

### 19. BTreeMap and BTreeSet

*Lesson*

**`depths` is a `BTreeMap`. What does this print?**

```rust
depths.insert(9, "east");
depths.insert(4, "north");
depths.insert(7, "bay");
println!("{depths:?}");
```

- Correct: `{4: "north", 7: "bay", 9: "east"}`. *The entries are sorted by key.*
- Wrong: `{9: "east", 4: "north", 7: "bay"}`. *The map doesn't remember the order in which you inserted the entries.*
- Wrong: `{7: "bay", 9: "east", 4: "north"}`. *These are sorted by value. A `BTreeMap` sorts by key.*
- Wrong: The order is unspecified. *That is true for a `HashMap`. A `BTreeMap` is always sorted.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 20. Write the index of a book

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: entry, then check the list

```rs
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Push a line several times

```rs
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            lines.push(i + 1);
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}
```

The app should reject it: 2 of 8 tests fail: “Build index ignores upper and lower case”, “Build index lists each line once”.

Why it is wrong: If a word appears twice on a line, the list must still contain this line only once.

#### Wrong: Lines from 0

```rs
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i)) {
                lines.push(i);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}
```

The app should reject it: 6 of 8 tests fail: “Build index counts empty lines”, “Build index ignores upper and lower case”, “Build index lists each line once”, “Build index lists the lines of each word”, “Build index works for long texts”, “Words on works together with index”.

Why it is wrong: `enumerate` starts at 0, but the first line has the number 1.

#### Wrong: Keep upper case

```rs
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_string()).or_insert(Vec::new());
            if !lines.contains(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}
```

The app should reject it: 2 of 8 tests fail: “Build index ignores upper and lower case”, “Words on works together with index”.

Why it is wrong: `The` and `the` are the same word in the index, so convert both to lower case.

#### Wrong: Return a HashMap

```rs
use std::collections::{BTreeMap, HashMap};

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if lines.contains(&line) {
            words.push(word.clone());
        }
    }
    words
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The function has to return a `BTreeMap`, which is a different type.

#### Wrong: Read the list at the place `line`

```rs
use std::collections::BTreeMap;

pub fn build_index(text: &str) -> BTreeMap<String, Vec<usize>> {
    let mut book_index = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        for word in line.split_whitespace() {
            let lines = book_index.entry(word.to_lowercase()).or_insert(Vec::new());
            if !lines.contains(&(i + 1)) {
                lines.push(i + 1);
            }
        }
    }
    book_index
}

pub fn words_on(book_index: &BTreeMap<String, Vec<usize>>, line: usize) -> Vec<String> {
    let mut words = Vec::new();
    for (word, lines) in book_index {
        if line < lines.len() && lines[line] == line {
            words.push(word.clone());
        }
    }
    words
}
```

The app should reject it: 2 of 8 tests fail: “Words on returns the words of a line”, “Words on works together with index”.

Why it is wrong: `lines[line]` reads the element at this place in the list. The question is whether the list contains the number.

#### Question after finishing

**Suppose the values were a `BTreeSet<usize>` instead of a `Vec<usize>`. What would be different in `build_index`?**

- Correct: The check for a line that is already there would not be necessary. *A set contains each value once, so `insert` can be called for every word.*
- Wrong: The words would no longer be sorted. *The words are the keys, and the `BTreeMap` still sorts those.*
- Wrong: The numbers would no longer be sorted. *A `BTreeSet` keeps its values in order.*
- Wrong: `entry` would no longer work. *`entry` works for every type of value. `or_insert` would insert an empty set.*

### 21. Choose a collection

*Lesson*

**Connect each job to the collection that fits best.**

- Print jobs, which are printed in the order in which they arrive goes to: `VecDeque`
- The phone number for each name, looked up very often goes to: `HashMap`
- The words of a dictionary with their meanings, printed from A to Z goes to: `BTreeMap`
- The numbers of all tickets that have already been used goes to: `HashSet`
- The water level of each day of a year, read by the number of the day goes to: `Vec`

Why: The jobs differ in what they do most: take from the front, look up a key, go through sorted keys, check whether a value is there, or read by index.

**A program stores the guests of a party in a `Vec<String>`, and a guest must not be on the list twice. What changes with a `HashSet<String>`?**

- Correct: The program no longer has to search the list before it adds a guest. *`insert` does nothing if the name is already there, and it returns `false`, so you know.*
- Correct: It is faster to check whether somebody is invited, if the list is long. *The set finds the name by its hash. A `Vec` compares one name after the other.*
- Wrong: The guests stay in the order in which they were added. *That is true for the `Vec`. The order of a `HashSet` is unspecified.*
- Wrong: The guests are sorted by name. *That would be a `BTreeSet`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 22. Keep a list of visitors

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A BTreeSet

```rs
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}
```

The app should accept it: all 5 tests pass.

#### Correct: A Vec

```rs
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        for other in &self.names {
            if other == name {
                return false;
            }
        }
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Return the names in the order of arrival

```rs
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        for other in &self.names {
            if other == name {
                return false;
            }
        }
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        self.names.clone()
    }
}
```

The app should reject it: 2 of 5 tests fail: “In order returns sorted names”, “Visitors can be many”.

Why it is wrong: A `Vec` keeps the order in which the names were added. For the result, they have to be sorted.

#### Wrong: A HashSet without sorting

```rs
use std::collections::HashSet;

pub struct Visitors {
    names: HashSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: HashSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in &self.names {
            list.push(name.clone());
        }
        list
    }
}
```

The app should reject it: 2 of 5 tests fail: “In order returns sorted names”, “Visitors can be many”.

Why it is wrong: A `HashSet` returns its values in an unspecified order.

#### Wrong: Add every name

```rs
pub struct Visitors {
    names: Vec<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: Vec::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.push(name.to_string());
        true
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = self.names.clone();
        list.sort();
        list
    }
}
```

The app should reject it: 3 of 5 tests fail: “Arrive returns false for a known name”, “In order returns sorted names”, “Visitors can be many”.

Why it is wrong: A name that is already there must not be added again.

#### Wrong: Move the set out of the struct

```rs
use std::collections::BTreeSet;

pub struct Visitors {
    names: BTreeSet<String>,
}

impl Visitors {
    pub fn new() -> Self {
        Self { names: BTreeSet::new() }
    }

    pub fn arrive(&mut self, name: &str) -> bool {
        self.names.insert(name.to_string())
    }

    pub fn count(&self) -> usize {
        self.names.len()
    }

    pub fn in_order(&self) -> Vec<String> {
        let mut list = Vec::new();
        for name in self.names {
            list.push(name.clone());
        }
        list
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `in_order` has only borrowed the struct, so the loop has to borrow the set.

#### Question after finishing

**A `HashSet` works too, if `in_order` sorts the names. When is that better than a `BTreeSet`?**

- Correct: If `arrive` is called very often, and `in_order` rarely. *A `HashSet` usually finds a name faster. It only needs the extra time for sorting when somebody wants the list.*
- Wrong: If `in_order` is called very often, and `arrive` rarely. *Then the names would be sorted again in every call. A `BTreeSet` always has them in order.*
- Wrong: If the same name arrives several times. *Both sets contain each name only once.*
- Wrong: Always, because a `HashSet` is sorted as well. *The order of a `HashSet` is unspecified.*

### 23. Quiz: collections

*Quiz*

The pass mark is 8 of 10. Get more than 2 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **A library stores different things. Connect each one to the type that fits best.**
   
   - The readers who are waiting for a book, served in the order in which they asked goes to: `VecDeque`
   - The title for the number of a book, looked up all day goes to: `HashMap`
   - The number of books for each year, printed from the oldest year to the newest goes to: `BTreeMap`
   - The numbers of all lost books, to check a book that somebody returns goes to: `HashSet`
   
   Why: Think about what happens most often: take from the front, look up by key, go through sorted keys, or check whether a value is there.

2. **`scores` is a mutable `Vec<u32>`. Someone writes `let ranking = scores.sort();`. What is the result?**
   
   - Correct: `scores` is sorted, and `ranking` is `()`. *`sort` changes the `Vec` itself and returns nothing.*
   - Wrong: `ranking` is a sorted copy, and `scores` stays the same. *For that, you would call `to_vec` or `clone` first, and sort the copy.*
   - Wrong: `ranking` is the sorted `Vec`, and `scores` has been moved. *`sort` only borrows the `Vec` mutably.*
   - Wrong: The program doesn't compile. *It compiles, but `ranking` is useless.*

3. **`boats` is a mutable `Vec<Boat>`, and you still need all boats after the loop. Which loop can add 1 to the field `seats` of each boat?**
   
   - Correct: `for boat in &mut boats { boat.seats += 1; }`. *Each `boat` is a mutable reference to an element of the `Vec`.*
   - Correct: `for boat in boats.iter_mut() { boat.seats += 1; }`. *`iter_mut` does the same as `&mut`.*
   - Wrong: `for boat in boats.iter() { boat.seats += 1; }`. *`iter` gives you shared references, so this doesn't compile.*
   - Wrong: `for mut boat in boats { boat.seats += 1; }`. *This moves the `Vec` into the loop, and the changed boats are dropped.*

4. **What does this program print?**
   
   ```rust
   let mut ages = HashMap::new();
   ages.insert("Ada", 36);
   let old = ages.insert("Ada", 37);
   println!("{} {old:?}", ages.len());
   ```
   
   - Correct: `1 Some(36)`. *The key is there already, so `insert` replaces the value and returns the old one.*
   - Wrong: `2 None`. *Each key is in the map only once.*
   - Wrong: `1 Some(37)`. *`insert` returns the value that was there before.*
   - Wrong: `1 None`. *`insert` returns `None` only if the key is new.*

5. **A map with the type `HashMap<char, u32>` counts the letters of a word. Which line belongs in the loop `for letter in word.chars()`?**
   
   - Correct: `*counts.entry(letter).or_insert(0) += 1;`. *A new letter starts with 0, and then every letter adds 1.*
   - Wrong: `counts.insert(letter, 1);`. *This replaces the old count, so each one would stay 1.*
   - Wrong: `*counts.entry(letter).or_insert(1) += 1;`. *A new letter would start with 1, and then 1 is added. So every count would be 1 too high.*
   - Wrong: `counts.get(&letter) += 1;`. *`get` returns an `Option` with a shared reference. You can't add a number to that.*

6. **Why doesn't this compile?**
   
   ```rust
   let price = prices.get("tea");
   prices.remove("milk");
   println!("{price:?}");
   ```
   
   - Correct: `price` borrows the map, and it is still used after the `remove`. *A reference to one value borrows the whole map, as with a `Vec`. With `.copied()`, `price` would be a number of its own.*
   - Wrong: `get` has moved the value out of the map. *`get` returns a reference. The value stays in the map.*
   - Wrong: `remove` returns a value that isn't used. *That is allowed. The value is dropped.*
   - Wrong: `milk` might not be in the map. *Then `remove` returns `None`. That is not an error.*

7. **You want to use your own struct `Seat { row: u32, letter: char }` as the key of a `HashMap`. What does it need?**
   
   - Correct: `#[derive(PartialEq, Eq, Hash)]`. *The map calculates the hash of a key and compares keys that could be the same.*
   - Wrong: `#[derive(Debug, Clone)]`. *These are useful for printing and copying, but a map doesn't need them.*
   - Wrong: A field with a number that no other seat has. *The keys are compared by all their fields. Two seats are the same if both fields are equal.*
   - Wrong: Nothing, because `u32` and `char` can already be keys. *The struct doesn't get the traits from its fields by itself. You have to derive them.*

8. **Which of these always print the elements in the same order?**
   
   - Correct: A loop over a `Vec`. *It goes from the first index to the last one.*
   - Correct: A loop over a `BTreeMap`. *It goes through the keys in ascending order.*
   - Wrong: A loop over a `HashMap`. *Its order is unspecified, and it is usually different every time you run the program.*
   - Wrong: A loop over a `HashSet`. *It works like a `HashMap`, so its order is unspecified too.*

9. **From “Borrowing”: `last` is the result of `queue.last()`, and it is still needed further down. Which of these can you do with the `Vec` before that?**
   
   - Correct: Read an element, such as `queue[0]`. *`last` contains a shared reference, and reading is allowed at the same time.*
   - Wrong: Call `queue.push(5)`. *`push` needs a mutable borrow, and the elements might move to a larger buffer.*
   - Wrong: Call `queue.sort()`. *`sort` changes the order of the elements, so it needs a mutable borrow too.*
   - Wrong: Move it with `let other = queue;`. *A value can't move while a reference to it is still needed.*

10. **From “Structs and enums”: `stock.get("rope")` returns an `Option<&u32>`. Which of these print the number, and 0 if there is no entry?**
   
   - Correct: `println!("{}", stock.get("rope").copied().unwrap_or(0));`. *`copied` turns it into an `Option<u32>`, and `unwrap_or` provides the 0.*
   - Correct: `match stock.get("rope") { Some(n) => println!("{n}"), None => println!("0") }`. *The `match` handles both cases.*
   - Wrong: `println!("{}", stock.get("rope").unwrap());`. *This panics if there is no entry.*
   - Wrong: `println!("{:?}", stock.get("rope"));`. *This prints `Some(5)` or `None`, not just the number.*

## Errors

### 1. Result and parse

*Lesson*

**Connect each expression to its value.**

- `"12".parse::<i32>()` goes to: `Ok(12)`
- `"-12".parse::<u32>()` goes to: An `Err`
- `"-12".parse::<i32>().unwrap_or(0)` goes to: `-12`
- `"1 2".parse::<i32>().unwrap_or(0)` goes to: `0`

Why: A `u32` can't be negative, so `parse` returns an `Err`. The space in `1 2` is an error too. `unwrap_or` returns the number itself, without the `Ok`.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Return a Result

*Lesson*

**A function has the return type `Result<u32, String>`. Which of these can be its last line?**

- Correct: `Ok(0)`. *0 is a `u32`, so this is a valid result.*
- Correct: `Err(String::from("no seats"))`. *The error has to be a `String`.*
- Wrong: `"7".parse::<u32>().unwrap_or(0)`. *This is a plain `u32`. It would have to be inside an `Ok`.*
- Wrong: `Err("no seats")`. *`"no seats"` is a `&str`, but the type of the error is `String`.*
- Wrong: `Ok(())`. *This function has to return a `u32`, and `()` isn't one.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. Check what a user typed

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: match, return and if let

```rs
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people)
        }
        Err(_) => Err(format!("not a valid number: {text}")),
    }
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}
```

The app should accept it: all 9 tests pass.

#### Wrong: Unwrap the number

```rs
pub fn read_people(text: &str) -> Result<u32, String> {
    let people = text.trim().parse::<u32>().unwrap();
    if people < 1 || people > 12 {
        return Err(format!("must be from 1 to 12, not {people}"));
    }
    Ok(people)
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}
```

The app should reject it: 2 of 9 tests fail: “Read people refuses what is not a number”, “Read people without any text”.

Why it is wrong: `unwrap` panics if the text isn't a number. The caller should get an `Err`.

#### Wrong: Return the plain number

```rs
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            people
        }
        Err(_) => Err(format!("not a valid number: {text}")),
    }
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The function returns a `Result`, so the number has to be inside an `Ok`.

#### Wrong: Forget the spaces

```rs
pub fn read_people(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people)
        }
        Err(_) => Err(format!("not a valid number: {text}")),
    }
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}
```

The app should reject it: 4 of 9 tests fail: “Read people accepts 1 to 12”, “Read people checks the range”, “Read people refuses what is not a number”, “Read people without any text”.

Why it is wrong: `parse` doesn't ignore spaces, so `" 4"` is an error without `trim`.

#### Wrong: Count bytes

```rs
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people)
        }
        Err(_) => Err(format!("not a valid number: {text}")),
    }
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.len();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        }
    }
    sum
}
```

The app should reject it: 2 of 9 tests fail: “Check name accepts up to 20 characters”, “Check name counts the characters”.

Why it is wrong: `len` returns the number of bytes. In UTF-8, `é` has two.

#### Wrong: Stop at the first wrong text

```rs
pub fn read_people(text: &str) -> Result<u32, String> {
    let text = text.trim();
    match text.parse::<u32>() {
        Ok(people) => {
            if people < 1 || people > 12 {
                return Err(format!("must be from 1 to 12, not {people}"));
            }
            Ok(people)
        }
        Err(_) => Err(format!("not a valid number: {text}")),
    }
}

pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err(String::from("the name is missing"));
    }
    let length = name.chars().count();
    if length > 20 {
        return Err(format!("{length} characters are too many"));
    }
    Ok(())
}

pub fn add_up(texts: &[String]) -> u32 {
    let mut sum = 0;
    for text in texts {
        if let Ok(number) = text.parse::<u32>() {
            sum += number;
        } else {
            break;
        }
    }
    sum
}
```

The app should reject it: 2 of 9 tests fail: “Add up skips what is not a number”, “Add up works with long lists”.

Why it is wrong: `add_up` should skip it and continue with the next one.

### 4. The ? operator

*Lesson*

**What does this program print?**

```rust
fn add(a: &str, b: &str) -> Result<u32, ParseIntError> {
    let a = a.parse::<u32>()?;
    println!("{a}");
    let b = b.parse::<u32>()?;
    println!("{b}");
    Ok(a + b)
}

fn main() {
    let result = add("2", "x");
    println!("{}", result.is_ok());
}
```

- Correct: `2` and `false`. *The second text isn't a number. So the second `?` ends the function, and the caller gets the `Err`.*
- Wrong: `2`, `0` and `true`. *`?` never makes up a value. For an `Err`, it returns from the function.*
- Wrong: `2` and `true`. *The caller gets the `Err`, so `is_ok` returns `false`.*
- Wrong: Only `false`. *The first two lines of `add` run before the error appears.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. An error returns to main

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 8 of 8, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
Ok(20) Err("too many")
```

### 6. Pass errors on with ?

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A question mark after every call that can fail

```rs
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Unwrap in the loop

```rs
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>().unwrap();
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}
```

The app should reject it: 1 of 6 tests fails: “Volume returns the first error”.

Why it is wrong: The program panics if a side isn't a number. With `?`, the caller gets the error.

#### Wrong: Forget the last Ok

```rs
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    volume
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `volume` is a `u32`, but the function returns a `Result`.

#### Wrong: Start with 0

```rs
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 0;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}
```

The app should reject it: 1 of 6 tests fails: “Volume multiplies the sides”.

Why it is wrong: A product that starts with 0 stays 0.

#### Wrong: Call check_name without ?

```rs
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name);
    let age = read_age(age)?;
    Ok(format!("{name} swims in group {}", age / 6))
}
```

The app should reject it: 2 of 6 tests fail: “Sign up checks the name first”, “Sign up passes on a missing name”.

Why it is wrong: The error is ignored, and the compiler warns you about an unused `Result`.

#### Wrong: Calculate with the Result

```rs
use std::num::ParseIntError;

pub fn volume(text: &str) -> Result<u32, ParseIntError> {
    let mut volume = 1;
    for side in text.split('x') {
        volume *= side.parse::<u32>()?;
    }
    Ok(volume)
}

/// The name must not be empty.
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("the name is missing"));
    }
    Ok(())
}

/// Swimmers have to be at least 6 years old.
fn read_age(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(age) => {
            if age >= 6 {
                Ok(age)
            } else {
                Err(format!("{age} is too young"))
            }
        }
        Err(_) => Err(format!("not an age: {text}")),
    }
}

pub fn sign_up(name: &str, age: &str) -> Result<String, String> {
    check_name(name)?;
    let age = read_age(age);
    Ok(format!("{name} swims in group {}", age / 6))
}
```

The app should reject it: it does not compile, with error E0369.

Why it is wrong: `read_age` returns a `Result`. You can't divide it before you have taken the number out.

### 7. Where you can use ?

*Lesson*

**`text` is a `&str`, and `numbers` is a `&[u32]`. In which of these functions does the `?` compile? Only look at the return type and the line with the `?`.**

- Correct: `-> Result<u32, ParseIntError>` with `text.parse::<u32>()?`. *The error of `parse` is a `ParseIntError`, and the function can return one.*
- Correct: `-> Option<u32>` with `numbers.first()?`. *For an empty slice, the function returns `None`.*
- Wrong: `-> u32` with `text.parse::<u32>()?`. *If `parse` fails, there is no `u32` to return, and an `Err` doesn't fit.*
- Wrong: `-> Option<u32>` with `text.parse::<u32>()?`. *`parse` returns a `Result`, but this function can only return `None` or `Some`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Repair misplaced question marks

*Exercise*

If you change nothing: it does not compile, with error E0277, E0277.

#### Correct: The return type follows the ?

```rs
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Unwrap instead of ?

```rs
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.').unwrap();
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}
```

The app should reject it: 1 of 6 tests fails: “Extension without a dot”.

Why it is wrong: This compiles, but it panics if there is no dot.

#### Wrong: Change only the return type

```rs
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    &file[dot + 1..]
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The last line still returns a plain `&str`, but it has to be inside a `Some`.

#### Wrong: Return an Option from set_price

```rs
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(prices: &mut HashMap<String, u32>, name: &str, text: &str) -> Option<()> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Some(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}
```

The app should reject it: it does not compile, with error E0277.

Why it is wrong: `parse` returns a `Result`, so `?` needs a function that returns a `Result`.

#### Wrong: Forget Ok(())

```rs
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain.clone())
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: Without it, the function returns nothing, but the signature says that it returns a `Result`.

#### Wrong: Return a reference to the name

```rs
use std::collections::HashMap;
use std::num::ParseIntError;

pub fn extension(file: &str) -> Option<&str> {
    let dot = file.find('.')?;
    Some(&file[dot + 1..])
}

pub fn set_price(
    prices: &mut HashMap<String, u32>,
    name: &str,
    text: &str,
) -> Result<(), ParseIntError> {
    let price = text.parse::<u32>()?;
    prices.insert(name.to_string(), price);
    Ok(())
}

pub fn captain(crews: &HashMap<String, Vec<String>>, boat: &str) -> Option<String> {
    let captain = crews.get(boat)?.first()?;
    Some(captain)
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `first` returns a reference to a string in the map, but the function returns a `String` of its own.

### 9. Your own errors: ok_or and let else

*Lesson*

**These lines are in a function that returns a `Result<u32, String>`. Connect each one to what happens if `line` is `none`.**

- `let n = line.parse::<u32>().unwrap_or(1);` goes to: The function continues, and `n` is 1
- `let n = line.parse::<u32>().unwrap();` goes to: The program panics
- `let Ok(n) = line.parse::<u32>() else { return Err(line.to_string()); };` goes to: The function returns `Err("none")`
- `let n = line.parse::<u32>()?;` goes to: The program doesn't compile

Why: In the last line, the error is a `ParseIntError`, but the function returns a `String` as its error.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Read a time

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: ok_or, let else and ?

```rs
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Pass on the error of parse

```rs
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let hour = hour.parse::<u32>()?;
    let minute = minute.parse::<u32>()?;
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
```

The app should reject it: it does not compile, with error E0277, E0277.

Why it is wrong: The error is a `ParseIntError`, but the function returns a `String`.

#### Wrong: Leave out the return

```rs
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        Err(format!("not a number: {hour}"))
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: The block after `else` must not reach its end.

#### Wrong: Accept 24:00

```rs
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 24 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
```

The app should reject it: 2 of 8 tests fail: “Duration passes on the errors”, “Minutes checks the range”.

Why it is wrong: The hours go from 0 to 23.

#### Wrong: Subtract without a check

```rs
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start)?;
    let end = minutes(end)?;
    Ok(end - start)
}
```

The app should reject it: 1 of 8 tests fails: “Duration refuses an end before the start”.

Why it is wrong: If the end is before the start, the subtraction overflows and panics.

#### Wrong: Unwrap in duration

```rs
pub fn minutes(time: &str) -> Result<u32, String> {
    let (hour, minute) = time.split_once(':').ok_or(format!("there is no colon in {time}"))?;
    let Ok(hour) = hour.parse::<u32>() else {
        return Err(format!("not a number: {hour}"));
    };
    let Ok(minute) = minute.parse::<u32>() else {
        return Err(format!("not a number: {minute}"));
    };
    if hour > 23 || minute > 59 {
        return Err(format!("there is no time {time}"));
    }
    Ok(hour * 60 + minute)
}

pub fn duration(start: &str, end: &str) -> Result<u32, String> {
    let start = minutes(start).unwrap();
    let end = minutes(end).unwrap();
    if end < start {
        return Err(String::from("the end is before the start"));
    }
    Ok(end - start)
}
```

The app should reject it: 1 of 8 tests fails: “Duration passes on the errors”.

Why it is wrong: A wrong time is the user's mistake, so the function should return the error.

### 11. Panic or Result?

*Lesson*

**In which of these situations should a function return a `Result`, and not panic?**

- Correct: A user types `abc` where a price is expected. *Users make typos. The program should tell them and ask again.*
- Correct: A program can't find the file with its settings. *Files can be missing or renamed, even if the code is right.*
- Correct: The text that arrived from another computer is incomplete. *Connections fail. That isn't a mistake in the code.*
- Wrong: A function that needs a sorted list is called with an unsorted one. *The code that calls it is wrong and has to be changed. An `assert!` finds this early.*
- Wrong: A calculation in the program results in month 13. *This is a mistake in the calculation. Continuing with a wrong number would only hide it.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 12. A Percent that is never above 100

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: assert! in new, let else in parse

```rs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Return a Result from new

```rs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Result<Percent, String> {
        if value > 100 {
            return Err(format!("{value} is more than 100 percent"));
        }
        Ok(Percent { value })
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Percent::new(value)
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0599, E0599, E0599).

Why it is wrong: The task asks for a panic, because this value doesn't come from a user. Then callers don't have to handle an error that can't happen in correct code.

#### Wrong: Let new check what the user typed

```rs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}
```

The app should reject it: 1 of 7 tests fails: “Parse checks the range”.

Why it is wrong: A user can type `120%`. That must not end the program.

#### Wrong: Correct the value silently

```rs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        Percent { value: value.min(100) }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}
```

The app should reject it: 1 of 7 tests fails: “New panics above 100”.

Why it is wrong: With `min`, the program continues with a wrong number, and nobody notices the mistake.

#### Wrong: Divide first

```rs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let Ok(value) = number.parse::<u32>() else {
            return Err(format!("not a number: {number}"));
        };
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount / 100 * self.value
    }
}
```

The app should reject it: 1 of 7 tests fails: “Of calculates a part”.

Why it is wrong: `99 / 100` is 0 for integers, so the result would be 0 for every amount below 100.

#### Wrong: Unwrap the number

```rs
pub struct Percent {
    value: u32,
}

impl Percent {
    pub fn new(value: u32) -> Percent {
        assert!(value <= 100, "{value} is more than 100 percent");
        Percent { value }
    }

    pub fn parse(text: &str) -> Result<Percent, String> {
        let Some(number) = text.strip_suffix('%') else {
            return Err(format!("the % is missing: {text}"));
        };
        let value = number.parse::<u32>().unwrap();
        if value > 100 {
            return Err(format!("more than 100: {value}"));
        }
        Ok(Percent::new(value))
    }

    pub fn of(&self, amount: u32) -> u32 {
        amount * self.value / 100
    }
}
```

The app should reject it: 1 of 7 tests fails: “Parse needs a number”.

Why it is wrong: The text comes from a user, so it can be anything.

### 13. Read and write files

*Lesson*

**`log.txt` doesn't exist yet. What does it contain after these two lines, if both succeed?**

```rust
fs::write("log.txt", "high\n")?;
fs::write("log.txt", "low\n")?;
```

- Correct: Only `low`. *`fs::write` replaces the whole content. To add something, read the file first and write the old and the new text together.*
- Wrong: `high` and `low`, on two lines. *`fs::write` doesn't append.*
- Wrong: Only `high`, and the second line returns an error. *An existing file isn't an error for `fs::write`. It is replaced.*
- Wrong: Nothing, because the file was never created. *`fs::write` creates the file if it doesn't exist.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 14. Add lines to a file

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Look at the kind of the error

```rs
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                String::new()
            } else {
                return Err(error);
            }
        }
    };
    text.push_str(line);
    text.push('\n');
    fs::write(path, text)
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Treat every error as an empty file

```rs
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = fs::read_to_string(path).unwrap_or(String::new());
    text.push_str(line);
    text.push('\n');
    fs::write(path, text)
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}
```

The app should reject it: 1 of 8 tests fails: “Add line never destroys a file”.

Why it is wrong: A file that isn't valid UTF-8 can't be read either. Then this function replaces its whole content.

#### Wrong: Return every error

```rs
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = fs::read_to_string(path)?;
    text.push_str(line);
    text.push('\n');
    fs::write(path, text)
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}
```

The app should reject it: 1 of 8 tests fails: “Add line creates the file”.

Why it is wrong: If the file doesn't exist yet, `add_line` should create it.

#### Wrong: Write only the new line

```rs
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    fs::write(path, format!("{line}\n"))
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}
```

The app should reject it: 2 of 8 tests fail: “Add line keeps the old lines”, “Add line never destroys a file”.

Why it is wrong: `fs::write` replaces everything that was in the file.

#### Wrong: Ignore the result of fs::write

```rs
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                String::new()
            } else {
                return Err(error);
            }
        }
    };
    text.push_str(line);
    text.push('\n');
    fs::write(path, text)
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
            result.push('\n');
        }
    }
    fs::write(to, result);
    Ok(removed)
}
```

The app should reject it: 1 of 8 tests fails: “Copy without empty lines returns the errors”.

Why it is wrong: If the file can't be written, the caller has to know. The compiler warns you about this too.

#### Wrong: Forget the newlines

```rs
use std::fs;
use std::io;

pub fn add_line(path: &str, line: &str) -> io::Result<()> {
    let mut text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                String::new()
            } else {
                return Err(error);
            }
        }
    };
    text.push_str(line);
    text.push('\n');
    fs::write(path, text)
}

pub fn copy_without_empty_lines(from: &str, to: &str) -> io::Result<usize> {
    let text = fs::read_to_string(from)?;
    let mut result = String::new();
    let mut removed = 0;
    for line in text.lines() {
        if line.is_empty() {
            removed += 1;
        } else {
            result.push_str(line);
        }
    }
    fs::write(to, result)?;
    Ok(removed)
}
```

The app should reject it: 2 of 8 tests fail: “Copy without empty lines creates the new file”, “Copy without empty lines removes them”.

Why it is wrong: `lines` returns the lines without their newlines, so all words end up on one line.

### 15. An enum for errors

*Lesson*

**`board` could also return its errors as a `String`, such as `the ferry is full`. What does the enum add?**

- Correct: A caller can match on the kind of error. *It can wait for the next ferry if this one is full, and give up if the car is too heavy.*
- Correct: If there is a new error, the compiler shows each `match` that doesn't handle it. *A new string would go unnoticed.*
- Correct: The error can contain values, such as the limit as a `u32`. *With a string, the caller would have to cut the number out of the text.*
- Wrong: The program can't panic any more. *An enum has nothing to do with panics. `unwrap` still panics for every `Err`.*
- Wrong: A message for the user is created automatically. *The enum has no message. You write one yourself, for example with `Display`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 16. Reserve seats

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Check the index first, then the seat

```rs
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}
```

The app should accept it: all 9 tests pass.

#### Wrong: No check for the index

```rs
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}
```

The app should reject it: 1 of 9 tests fails: “Reserve needs a seat that exists”.

Why it is wrong: `seats[seat]` panics if there is no such seat.

#### Wrong: Move the name out

```rs
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = seats[seat] {
        return Err(SeatError::Taken(owner));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}
```

The app should reject it: it does not compile, with error E0508.

Why it is wrong: `seats` is only borrowed, so the name can't move into the error. Clone it.

#### Wrong: Return the wrong name

```rs
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if seats[seat].is_some() {
        return Err(SeatError::Taken(name.to_string()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}
```

The app should reject it: 3 of 9 tests fail: “Cancel makes the seat free again”, “Reserve accepts every name”, “Reserve refuses a seat that is taken”.

Why it is wrong: `Taken` contains the name of the owner, not of the person who wants the seat.

#### Wrong: Leave the name in the seat

```rs
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].clone().ok_or(SeatError::NotTaken)
}
```

The app should reject it: 4 of 9 tests fail: “Cancel frees only one seat”, “Cancel makes the seat free again”, “Cancel needs a seat that is taken”, “Cancel returns the name”.

Why it is wrong: With `clone`, the seat is still taken after `cancel`.

#### Wrong: Return an Option from cancel

```rs
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take()
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: `take` returns an `Option`, but the function returns a `Result`.

### 17. Display: a message for your error

*Lesson*

**`BoardError` has the `Display` from above and also `#[derive(Debug)]`. `result` is `Err(BoardError::Full)`. Which of these contain the text `the ferry is full`?**

- Correct: `format!("Sorry, {}.", BoardError::Full)`. *`{}` uses your message.*
- Correct: `BoardError::Full.to_string()`. *`to_string` uses `Display` too.*
- Wrong: `format!("{:?}", BoardError::Full)`. *`{:?}` prints the name of the variant, `Full`.*
- Wrong: The message of the panic from `result.unwrap()`. *`unwrap` prints the error with `{:?}`, so the message contains `Full`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 18. Repair a parser that crashes

*Exercise*

If you change nothing: it does not compile, with error E0277.

#### Correct: Each function reports what it knows

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "there is no comma"),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Use ? in parse_boats

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "there is no comma"),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for line in text.lines() {
        boats.push(parse_line(line)?);
    }
    Ok(boats)
}
```

The app should reject it: it does not compile, with error E0277.

Why it is wrong: The error of `parse_line` is a `Problem`, but `parse_boats` returns a `LineError` with the number of the line.

#### Wrong: Count the lines from 0

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "there is no comma"),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i, problem }),
        }
    }
    Ok(boats)
}
```

The app should reject it: 2 of 8 tests fail: “Parse boats returns the first problem”, “Parse boats works with long texts”.

Why it is wrong: `enumerate` starts at 0, but the first line has the number 1.

#### Wrong: Accept a missing name

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "there is no comma"),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}
```

The app should reject it: 2 of 8 tests fail: “Parse boats returns the first problem”, “Parse line needs a name”.

Why it is wrong: `split_once` returns an empty string if nothing is in front of the comma. That isn't a `None`.

#### Wrong: Skip the wrong lines

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "there is no comma"),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for line in text.lines() {
        if let Ok(boat) = parse_line(line) {
            boats.push(boat);
        }
    }
    Ok(boats)
}
```

The app should reject it: 2 of 8 tests fail: “Parse boats returns the first problem”, “Parse boats works with long texts”.

Why it is wrong: The user never learns that some boats are missing.

#### Wrong: The line number in both messages

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Boat {
    pub name: String,
    pub seats: u32,
}

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoName,
    NotANumber(String),
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Problem::NoComma => write!(f, "line {}: there is no comma", self.line),
            Problem::NoName => write!(f, "the name is missing"),
            Problem::NotANumber(text) => write!(f, "not a number: {text}"),
        }
    }
}

pub fn parse_line(line: &str) -> Result<Boat, Problem> {
    let (name, seats) = line.split_once(',').ok_or(Problem::NoComma)?;
    let name = name.trim();
    let seats = seats.trim();
    if name.is_empty() {
        return Err(Problem::NoName);
    }
    let Ok(seats) = seats.parse::<u32>() else {
        return Err(Problem::NotANumber(seats.to_string()));
    };
    Ok(Boat { name: name.to_string(), seats })
}

pub fn parse_boats(text: &str) -> Result<Vec<Boat>, LineError> {
    let mut boats = Vec::new();
    for (i, line) in text.lines().enumerate() {
        match parse_line(line) {
            Ok(boat) => boats.push(boat),
            Err(problem) => return Err(LineError { line: i + 1, problem }),
        }
    }
    Ok(boats)
}
```

The app should reject it: it does not compile, with error E0609.

Why it is wrong: `LineError` adds the number already. A `Problem` doesn't know it.

### 19. From: let ? convert the error

*Lesson*

**`read_size` has the return type `Result<u32, SizeError>`, and the `impl From<ParseIntError> for SizeError` exists. What does `text.parse::<u32>()?` do in it if `text` is `big`?**

- Correct: It calls `SizeError::from` with the error, and returns the result in an `Err`. *First it converts the error, then it returns from the function.*
- Wrong: It returns the `ParseIntError` unchanged. *The function promises a `SizeError`, so the error has to be converted.*
- Wrong: It returns the `u32` 0. *`?` never makes up a value. For an `Err`, it returns from the function.*
- Wrong: It panics with the message from `SizeError`. *`?` never panics. That is what `unwrap` does.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 20. Load and save a setting

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432, E0308, E0308, E0308, E0614).

#### Correct: Two conversions, then only ?

```rs
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Only one From

```rs
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}



pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}
```

The app should reject it: it does not compile, with error E0277.

Why it is wrong: `parse` returns a different error than `fs::read_to_string`, so each of them needs its own `impl`.

#### Wrong: Forget the newline at the end

```rs
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let value = text.parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}
```

The app should reject it: 4 of 8 tests fail: “Load checks the range”, “Load needs a number”, “Load reads the value”, “Save writes the value”.

Why it is wrong: The text is `40` and a newline, and `parse` returns an error for that.

#### Wrong: Return the result of fs::write

```rs
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))
}
```

The app should reject it: it does not compile, with error E0308.

Why it is wrong: Its error is an `io::Error`. Without a `?`, nothing converts it.

#### Wrong: Write first, check later

```rs
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path)?;
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    fs::write(path, format!("{value}\n"))?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(())
}
```

The app should reject it: 1 of 8 tests fails: “Save refuses a value above 100”.

Why it is wrong: The file already contains the wrong number when the function returns the error.

#### Wrong: Use a default for a missing file

```rs
use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum SettingError {
    File(io::Error),
    NotANumber(ParseIntError),
    TooLarge(u32),
}

impl fmt::Display for SettingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SettingError::File(error) => {
                write!(f, "file error: {error}")
            }
            SettingError::NotANumber(error) => {
                write!(f, "not a number: {error}")
            }
            SettingError::TooLarge(value) => {
                write!(f, "{value} is more than 100")
            }
        }
    }
}

impl From<io::Error> for SettingError {
    fn from(error: io::Error) -> SettingError {
        SettingError::File(error)
    }
}

impl From<ParseIntError> for SettingError {
    fn from(error: ParseIntError) -> SettingError {
        SettingError::NotANumber(error)
    }
}

pub fn load(path: &str) -> Result<u32, SettingError> {
    let text = fs::read_to_string(path).unwrap_or(String::from("50"));
    let value = text.trim().parse::<u32>()?;
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    Ok(value)
}

pub fn save(path: &str, value: u32) -> Result<(), SettingError> {
    if value > 100 {
        return Err(SettingError::TooLarge(value));
    }
    fs::write(path, format!("{value}\n"))?;
    Ok(())
}
```

The app should reject it: 1 of 8 tests fails: “Load needs a file”.

Why it is wrong: The task asks for the error `File`. With a default, nobody learns that the setting is gone.

### 21. Stop at the first error, or report all

*Lesson*

**Connect each job to the return type that fits best.**

- Look up the name for a number. A missing name needs no explanation. goes to: `Option<String>`
- Open a file and read its first line. Without the file, nothing works. goes to: `Result<String, io::Error>`
- Check a form and show every mistake. A form with mistakes isn't used. goes to: `Result<Form, Vec<String>>`
- Read a long list of measurements. Use all good ones and mention the others. goes to: `(Vec<f64>, Vec<String>)`

Why: Ask what the caller does next: only notice that nothing is there, handle one error, show all of them, or continue with the good values.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 22. Report every wrong line

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Two collections for the result, one for the search

```rs
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Return the first error

```rs
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => return Err(vec![LineError { line: line_number, problem }]),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
```

The app should reject it: 2 of 6 tests fail: “Seating ignores wrong lines when it compares”, “Seating reports every wrong line”.

Why it is wrong: With `return`, the user sees only one of the wrong lines.

#### Wrong: Count the lines from 0

```rs
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest.clone(), line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
```

The app should reject it: 5 of 6 tests fail: “Seating always names the first line of the guest”, “Seating ignores wrong lines when it compares”, “Seating reports a guest who is there twice”, “Seating reports every wrong line”, “Seating works with long lists”.

Why it is wrong: `enumerate` starts at 0, but the first line has the number 1.

#### Wrong: Name the previous line of the guest

```rs
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.insert(guest.clone(), line_number) {
                    let problem = Problem::SameGuest { first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
```

The app should reject it: 2 of 6 tests fail: “Seating always names the first line of the guest”, “Seating reports every wrong line”.

Why it is wrong: `insert` replaces the number of the line. For the third line of a guest, `first` would then be the second one.

#### Wrong: Use ? on parse_line

```rs
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let first_lines: HashMap<String, usize> = HashMap::new();
    for line in text.lines() {
        let (guest, table) = parse_line(line)?;
        if !first_lines.contains_key(&guest) {
            tables.entry(table).or_insert(Vec::new()).push(guest);
        }
    }
    Ok(tables)
}
```

The app should reject it: it does not compile, with error E0277.

Why it is wrong: `?` returns a `Problem`, but this function returns a list of errors. And it would stop at the first one.

#### Wrong: Use the name after it has moved

```rs
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, PartialEq)]
pub enum Problem {
    NoComma,
    NoTable(String),
    SameGuest { first: usize },
}

#[derive(Debug, PartialEq)]
pub struct LineError {
    pub line: usize,
    pub problem: Problem,
}

/// Returns the guest and the table of a single line.
fn parse_line(
    line: &str,
) -> Result<(String, u32), Problem> {
    let (guest, table) = line
        .split_once(',')
        .ok_or(Problem::NoComma)?;
    let guest = guest.trim().to_string();
    let table = table.trim().to_string();
    let Ok(number) = table.parse::<u32>() else {
        return Err(Problem::NoTable(table));
    };
    Ok((guest, number))
}

pub fn seating(text: &str) -> Result<BTreeMap<u32, Vec<String>>, Vec<LineError>> {
    let mut tables = BTreeMap::new();
    let mut errors = Vec::new();
    let mut first_lines = HashMap::new();
    for (i, line) in text.lines().enumerate() {
        let line_number = i + 1;
        match parse_line(line) {
            Ok((guest, table)) => {
                if let Some(first) = first_lines.get(&guest) {
                    let problem = Problem::SameGuest { first: *first };
                    errors.push(LineError { line: line_number, problem });
                } else {
                    first_lines.insert(guest, line_number);
                    tables.entry(table).or_insert(Vec::new()).push(guest);
                }
            }
            Err(problem) => errors.push(LineError { line: line_number, problem }),
        }
    }
    if errors.is_empty() {
        Ok(tables)
    } else {
        Err(errors)
    }
}
```

The app should reject it: it does not compile, with error E0382.

Why it is wrong: The first map owns the name, so the list of the table needs a clone.

### 23. Quiz: errors

*Quiz*

The pass mark is 8 of 10. Get more than 2 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **Connect each situation to what the function should do.**
   
   - Find a player with a given name in a list. There may be none. goes to: Return an `Option`
   - Read a date that a user typed, and explain what is wrong with it. goes to: Return a `Result` with an error of your own
   - Read a text file and leave it to the caller to handle a failure. goes to: Return an `io::Result`
   - Return the name of a weekday from 1 to 7. The program calculated the number, and it is 8. goes to: Panic
   
   Why: If the value can be missing for only one reason, an `Option` is enough. If there is a reason to report, use a `Result`. An impossible value is a mistake in the code, so a panic shows it early.

2. **`text` is a `&str` with the value `300`. Which of these are an `Ok`?**
   
   - Correct: `text.parse::<u32>()`. *300 fits into a `u32`.*
   - Correct: `text.parse::<f64>()`. *An integer is also a valid floating-point number.*
   - Wrong: `text.parse::<u8>()`. *The largest `u8` is 255, so this is an `Err`.*
   - Wrong: `text.parse::<bool>()`. *Only `true` and `false` are valid for a `bool`.*

3. **What does this program print?**
   
   ```rust
   fn half(n: u32) -> Result<u32, String> {
       if n % 2 == 1 {
           return Err(format!("{n} is odd"));
       }
       Ok(n / 2)
   }
   
   fn quarter(n: u32) -> Result<u32, String> {
       let n = half(n)?;
       half(n)
   }
   
   fn main() {
       println!("{:?}", quarter(6));
   }
   ```
   
   - Correct: `Err("3 is odd")`. *The first call returns `Ok(3)`, and the `?` takes the 3 out. The second call fails with 3, and its result is returned as it is.*
   - Wrong: `Err("6 is odd")`. *6 is even, so the first call succeeds.*
   - Wrong: `Ok(3)`. *3 is only the result of the first call.*
   - Wrong: Nothing, because the last line of `quarter` needs an `Ok`. *`half(n)` already is a `Result` of the right type.*

4. **This function doesn't compile. Which changes repair it?**
   
   ```rust
   fn first_word(line: &str) -> Result<&str, String> {
       let end = line.find(' ')?;
       Ok(&line[..end])
   }
   ```
   
   - Correct: Write `line.find(' ').ok_or(String::from("no space"))?`. *`ok_or` turns the `Option` from `find` into a `Result`.*
   - Correct: Change the return type to `Option<&str>`, and `Ok` to `Some`. *Then the `?` can return a `None`.*
   - Correct: Use `let Some(end) = line.find(' ') else { return Err(String::from("no space")); };`. *This needs no `?`.*
   - Wrong: Remove the `?`. *Then `end` would be an `Option<usize>`, and a range needs the number.*

5. **`parts` is a `Vec<&str>`. Which statement about this line is true?**
   
   ```rust
   let Some(first) = parts.first() else { return 0; };
   ```
   
   - Correct: After it, `first` exists in the rest of the function. *That is the difference from `if let`, where the variable exists only inside the block.*
   - Wrong: For an empty `Vec`, `first` is 0. *The function returns 0. `first` never gets a value then.*
   - Wrong: The block after `else` could also be `{ println!("empty"); }`. *The block must not reach its end. Without a value for `first`, the function can't continue.*
   - Wrong: It panics if `parts` is empty. *It returns from the function.*

6. **Which of these are good reasons to use `unwrap`, `expect` or `assert!`?**
   
   - Correct: In a test, a value should be there. *If it isn't, the test should fail, and a panic does that.*
   - Correct: A function needs a list with at least one element, and says so in its documentation. *A call with an empty list is a mistake in the code. `assert!` finds it early.*
   - Wrong: The file with the settings should always be there. *Files can be deleted. That isn't a mistake in the code, so return a `Result`.*
   - Wrong: The user was told to type a number. *Users make typos. The program should ask again and not crash.*

7. **A program loads its notes and saves them again later:**
   
   ```rust
   let path = "notes.txt";
   let old = fs::read_to_string(path).unwrap_or(String::new());
   fs::write(path, old + "buy rope\n")?;
   ```
   
   What is the danger?
   
   - Correct: If the file exists but can't be read, its content is lost. *`unwrap_or` treats every error like a missing file. Then `fs::write` replaces the old notes. Check whether `error.kind()` is `NotFound`.*
   - Wrong: If the file doesn't exist, the program panics. *`unwrap_or` never panics. A missing file is the one case that works.*
   - Wrong: The old notes are always replaced. *Usually `old` contains the old text, so it is written again.*
   - Wrong: `fs::write` fails if the file already exists. *It replaces the content of an existing file.*

8. **Your enum `LoadError` is the error type of a function. Connect each goal to what you write.**
   
   - Print the error with `{:?}` goes to: `#[derive(Debug)]`
   - Compare two errors with `==` goes to: `#[derive(PartialEq)]`
   - Print a sentence for users with `{}` goes to: `impl fmt::Display for LoadError`
   - Use `?` after a function that returns an `io::Error` goes to: `impl From<io::Error> for LoadError`
   
   Why: The compiler can derive `Debug` and `PartialEq` from the variants. The sentence for users and the conversion are your decision, so you write them yourself.

9. **From “Structs and enums”: `result` is a `Result<String, String>`, and you still need it afterwards. Which of these work?**
   
   - Correct: `match &result { Ok(text) => println!("{text}"), Err(error) => println!("{error}") }`. *With `&result`, the variables in the patterns are references.*
   - Correct: `if let Ok(text) = &result { println!("{text}"); }`. *This only borrows `result` too.*
   - Wrong: `match result { Ok(text) => println!("{text}"), Err(error) => println!("{error}") }`. *The patterns move the `String` out of `result`.*
   - Wrong: `println!("{}", result.unwrap());`. *`unwrap` takes ownership of the `Result`.*

10. **From “Collections”: `errors` is a `HashMap<String, u32>` that counts how often each message appears. Which line counts `message`, a `String`?**
   
   - Correct: `*errors.entry(message).or_insert(0) += 1;`. *A new message starts with 0, and then every message adds 1.*
   - Wrong: `errors.insert(message, 1);`. *This replaces the old count.*
   - Wrong: `errors.get_mut(&message).unwrap() += 1;`. *It needs a `*` in front, and it would still panic for a new message.*
   - Wrong: `errors.entry(message).or_insert(0) += 1;`. *`or_insert` returns a reference to the count. To change the number, you need `*`.*

## Crates and tests

### 1. Modules: mod and pub

*Lesson*

**A program has this module. Which lines compile in `main`?**

```rust
mod prices {
    fn discount(price: u32) -> u32 {
        price / 10
    }

    pub fn reduced(price: u32) -> u32 {
        price - discount(price)
    }
}
```

- Correct: `let price = prices::reduced(50);`. *`reduced` is public. It can use the private `discount`, because both are in the same module.*
- Wrong: `let price = prices::discount(50);`. *`discount` is private, so only code in `prices` can call it.*
- Wrong: `let price = reduced(50);`. *Without `use prices::reduced;`, `main` needs the whole path, `prices::reduced`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Private fields

*Lesson*

**A module contains this struct. What can code outside of the module do?**

```rust
pub struct Account {
    pub owner: String,
    balance: u32,
}
```

- Correct: Read `account.owner`. *The field has its own `pub`.*
- Correct: Call a public method that changes the balance. *The method is inside the module, so it can use the private field.*
- Wrong: Read `account.balance`. *`pub struct` doesn't make the fields public. This one is private.*
- Wrong: Create one with `Account { owner, balance: 5 }`. *You would have to write every field, but `balance` is private.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. What can main use?

*Predict*

**Which lines in `main` does the compiler accept?**

- Correct: `let mut books = vec![Book::new("Dune")];`. *`new` is public. It is in the module, so it can write the private field `copies`.*
- Correct: `shelf::lend_all(&mut books);`. *`lend_all` is public. It can call the private `lend`, because both are in the same module.*
- Correct: `println!("{}", books[0].title);`. *The field `title` has its own `pub`.*
- Wrong: `books[0].lend();`. *`lend` has no `pub`. Does it help that the type is public?*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the compiler's error, E0624.

### 4. Write a module for a vault

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (nothing_else_is_public, E0432).

#### Correct: Two private fields

```rs
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                return true;
            }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
```

The app should accept it: all 8 tests pass.

#### Wrong: Make the fields public

```rs
pub mod vault {
    pub struct Vault {
        pub code: u32,
        pub tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                return true;
            }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
```

The app should reject it: 1 of 8 tests fails: “Nothing else is public”.

Why it is wrong: With a public field, anybody can write `vault.tries = 3` and try all codes.

#### Wrong: Forget pub in front of the methods

```rs
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                return true;
            }
            self.tries -= 1;
            false
        }

        fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624, E0624).

Why it is wrong: `impl` blocks don't make their methods public, even if the type is public.

#### Wrong: Let the right code open a blocked vault

```rs
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if code == self.code {
                self.tries = 3;
                return true;
            }
            if self.tries > 0 {
                self.tries -= 1;
            }
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
```

The app should reject it: 1 of 8 tests fails: “Open is blocked after three wrong codes”.

Why it is wrong: The task says that a blocked vault stays closed forever.

#### Wrong: Count all wrong codes

```rs
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                return true;
            }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
```

The app should reject it: 1 of 8 tests fails: “Open gives the tries back”.

Why it is wrong: Only wrong codes in a row count. After a right one, there are three tries again.

### 5. One file for each module

*Lesson*

**A program consists of `src/main.rs`, `src/menu.rs` and `src/prices.rs`. A function in `src/menu.rs` calls `prices::total(4)`. Which lines does the program need for that?**

- Correct: `mod menu;` in `src/main.rs`. *Otherwise, the compiler never reads `src/menu.rs`.*
- Correct: `mod prices;` in `src/main.rs`. *All files are named in the crate root, including those that `main` doesn't use itself.*
- Correct: `use crate::prices;` in `src/menu.rs`. *The path has to start at the crate root, because `prices` isn't inside `menu`.*
- Wrong: `mod prices;` in `src/menu.rs`. *That would be a module inside `menu`, in a file `src/menu/prices.rs`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Repair a library in several files

*Exercise*

If you change nothing: it does not compile, with error E0425, E0433.

#### Correct: Name the files, import with crate

In `src/lib.rs`:

```rs
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
```

In `src/prices.rs`:

```rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
```

In `src/tickets.rs`:

```rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
```

In `src/snacks.rs`:

```rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Make the fields of Hall public

In `src/lib.rs`:

```rs
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
```

In `src/prices.rs`:

```rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
```

In `src/tickets.rs`:

```rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.rows * hall.seats_per_row {
        return None;
    }
    Some(sum)
}
```

In `src/snacks.rs`:

```rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
```

In `src/seats.rs`:

```rs
pub struct Hall {
    pub rows: u32,
    pub seats_per_row: u32,
}

impl Hall {
    pub fn new(rows: u32, seats_per_row: u32) -> Self {
        Self { rows, seats_per_row }
    }

    /// The number of seats in the whole hall.
    pub fn size(&self) -> u32 {
        self.rows * self.seats_per_row
    }
}
```

The app should reject it: 1 of 7 tests fails: “Hall keeps its fields private”.

Why it is wrong: It compiles, but now all other code depends on these fields. The method `size` returns the same number.

#### Wrong: Write mod prices in tickets.rs

In `src/lib.rs`:

```rs
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
```

In `src/prices.rs`:

```rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
```

In `src/tickets.rs`:

```rs
mod prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
```

In `src/snacks.rs`:

```rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
```

The app should reject it: it does not compile, with error E0583.

Why it is wrong: That is a new module inside `tickets`, so the compiler looks for `src/tickets/prices.rs`.

#### Wrong: Forget the line for snacks

In `src/lib.rs`:

```rs
pub mod prices;
pub mod seats;
pub mod tickets;
```

In `src/prices.rs`:

```rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
```

In `src/tickets.rs`:

```rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
```

In `src/snacks.rs`:

```rs
pub fn popcorn(people: u32) -> u32 {
    people / 2 + people % 2
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0432).

Why it is wrong: The compiler doesn't read `src/snacks.rs` until `src/lib.rs` names it.

#### Wrong: Round down

In `src/lib.rs`:

```rs
pub mod prices;
pub mod seats;
pub mod snacks;
pub mod tickets;
```

In `src/prices.rs`:

```rs
/// The price of a ticket for a person of this age.
pub fn price(age: u32) -> u32 {
    if age < 14 { 6 } else { 11 }
}
```

In `src/tickets.rs`:

```rs
use crate::prices;
use crate::seats::Hall;

/// What the tickets of a group cost, or `None` if
/// the hall has too few seats for the group.
pub fn group_price(hall: &Hall, ages: &[u32]) -> Option<u32> {
    let mut people = 0;
    let mut sum = 0;
    for age in ages {
        people += 1;
        sum += prices::price(*age);
    }
    if people > hall.size() {
        return None;
    }
    Some(sum)
}
```

In `src/snacks.rs`:

```rs
pub fn popcorn(people: u32) -> u32 {
    people / 2
}
```

The app should reject it: 1 of 7 tests fails: “Popcorn is one bag for two”.

Why it is wrong: For 3 people, `3 / 2` is 1, and one person gets nothing.

### 7. A library and a program

*Lesson*

**A package called `harbour` has a library with the modules `boats` and `tide`, and a program. Connect each place to the path that finds `tide` there.**

- In `src/main.rs` goes to: `harbour::tide`
- In `src/boats.rs` goes to: `crate::tide`
- In `src/lib.rs` goes to: `tide`

Why: For the program, the library is another crate, so the path starts with its name. In the library, `crate::` starts at its crate root. In `src/lib.rs` you are there already, so `tide` is enough.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 8. Split a program into modules

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0433, E0433).

#### Correct: Two modules and a short main

In `src/main.rs`:

```rs
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
```

In `src/lib.rs`:

```rs
pub mod report;
pub mod votes;
```

In `src/votes.rs`:

```rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
```

In `src/report.rs`:

```rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Name the modules in main.rs

In `src/main.rs`:

```rs
mod report;
mod votes;

use report::table;
use votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
```

In `src/lib.rs`:

```rs
pub mod report;
pub mod votes;
```

In `src/votes.rs`:

```rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
```

In `src/report.rs`:

```rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
```

The app should reject it: 1 of 5 tests fails: “Main contains only main”.

Why it is wrong: `mod` lines in `src/main.rs` compile both files a second time, as part of the program. The library is there already, so use it.

#### Wrong: Use crate in main.rs

In `src/main.rs`:

```rs
use crate::report::table;
use crate::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
```

In `src/lib.rs`:

```rs
pub mod report;
pub mod votes;
```

In `src/votes.rs`:

```rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
```

In `src/report.rs`:

```rs
use std::collections::BTreeMap;

fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
```

The app should reject it: it does not compile, with error E0432, E0432.

Why it is wrong: In `src/main.rs`, `crate` means the program. The modules are in the library, and that is called `exercise`.

#### Wrong: Make bar public

In `src/main.rs`:

```rs
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
```

In `src/lib.rs`:

```rs
pub mod report;
pub mod votes;
```

In `src/votes.rs`:

```rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
```

In `src/report.rs`:

```rs
use std::collections::BTreeMap;

pub fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
```

The app should reject it: 1 of 5 tests fails: “Bar is private”.

Why it is wrong: It works, but now other code can use `bar` too. A function that only one module needs stays private.

#### Wrong: Forget the use line in report.rs

In `src/main.rs`:

```rs
use exercise::report::table;
use exercise::votes::count_votes;

fn main() {
    let text = "tea\nmilk\ntea\n\nwater\ntea\nmilk\n";
    let votes = count_votes(text);
    print!("{}", table(&votes));
}
```

In `src/lib.rs`:

```rs
pub mod report;
pub mod votes;
```

In `src/votes.rs`:

```rs
use std::collections::BTreeMap;

pub fn count_votes(text: &str) -> BTreeMap<String, u32> {
    let mut votes = BTreeMap::new();
    for line in text.lines() {
        let name = line.trim();
        if !name.is_empty() {
            let entry = votes.entry(name.to_string());
            *entry.or_insert(0) += 1;
        }
    }
    votes
}
```

In `src/report.rs`:

```rs
fn bar(count: u32) -> String {
    let mut bar = String::new();
    for _ in 0..count {
        bar.push('#');
    }
    bar
}

pub fn table(votes: &BTreeMap<String, u32>) -> String {
    let mut table = String::new();
    for (drink, count) in votes {
        let marks = bar(*count);
        let line = format!("{drink}: {marks} {count}");
        table.push_str(&line);
        table.push('\n');
    }
    table
}
```

The app should reject it: it does not compile, with error E0425.

Why it is wrong: A `use` line works only in its own file.

### 9. Command-line arguments

*Lesson*

**You type `cargo run -- add 3 "two words"`. The program starts with `let args: Vec<String> = env::args().collect();`. What is true?**

- Correct: `args.len()` is 4. *The program itself comes first, followed by `add`, `3` and `two words`.*
- Correct: `args[2]` is the string `3`. *`args[1]` is `add`, and the next one is `3`. It is a `String` and not a number.*
- Wrong: `args.len()` is 5. *The quotes keep `two words` together as one argument.*
- Wrong: `args[0]` is `add`. *The first element is the program itself.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Turn arguments into a command

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: One arm for each command

```rs
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Forget as_str

```rs
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}
```

The app should reject it: it does not compile, with error E0308, E0308, E0308, E0308.

Why it is wrong: `name` is a `&String`, and the patterns are `&str`.

#### Wrong: Take the last argument as the title

```rs
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

fn argument(args: &[String]) -> Result<Option<&String>, String> {
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}
```

The app should reject it: 1 of 7 tests fails: “Parse command refuses too many arguments”.

Why it is wrong: Without quotes, `play Harbour Lights` has two arguments after the command. The task calls that too many.

#### Wrong: Use [] for the arguments

```rs
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let name = &args[0];
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}
```

The app should reject it: 1 of 7 tests fails: “Parse command needs a command that exists”.

Why it is wrong: `args[0]` panics if there is no command. The user should get a message.

#### Wrong: Move the title out of the slice

```rs
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            if volume > 100 {
                return Err(format!("the volume goes up to 100, not {volume}"));
            }
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(*title))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `args` is only borrowed. The command needs a string of its own, so clone the title.

#### Wrong: Accept every volume

```rs
#[derive(Debug, PartialEq)]
pub enum Command {
    Stop,
    Skip(u32),
    Volume(u32),
    Play(String),
}

pub fn parse_command(args: &[String]) -> Result<Command, String> {
    let Some(name) = args.first() else {
        return Err(String::from("no command"));
    };
    match name.as_str() {
        "stop" => {
            if args.len() > 1 {
                return Err(String::from("too many arguments"));
            }
            Ok(Command::Stop)
        }
        "skip" => match argument(args)? {
            Some(text) => Ok(Command::Skip(number(text)?)),
            None => Ok(Command::Skip(1)),
        },
        "volume" => {
            let Some(text) = argument(args)? else {
                return Err(String::from("volume needs a number"));
            };
            let volume = number(text)?;
            Ok(Command::Volume(volume))
        }
        "play" => {
            let Some(title) = argument(args)? else {
                return Err(String::from("play needs a title"));
            };
            Ok(Command::Play(title.clone()))
        }
        other => Err(format!("unknown command: {other}")),
    }
}

/// The argument after the name of the command, if there is one.
fn argument(args: &[String]) -> Result<Option<&String>, String> {
    if args.len() > 2 {
        return Err(String::from("too many arguments"));
    }
    Ok(args.get(1))
}

fn number(text: &str) -> Result<u32, String> {
    match text.parse::<u32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("not a number: {text}")),
    }
}
```

The app should reject it: 1 of 7 tests fails: “Parse command volume”.

Why it is wrong: The largest volume is 100.

### 11. Error messages and exit codes

*Lesson*

**Connect each situation in a command-line program to what fits. Use every answer once.**

- Show the number that the user asked for goes to: `println!`
- Tell the user that an argument is missing goes to: `eprintln!`
- Let a script know that something failed goes to: `process::exit(1)`
- Stop because of a mistake in the code goes to: `panic!`

Why: Results go to the standard output, and messages about problems to the standard error. A script can't read a message, so it looks at the exit code. A panic is for mistakes that only a programmer can repair.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 12. Read what the user types

*Lesson*

**A program contains `for line in io::stdin().lines()`, without a `break` or a `?` in the loop. When does the loop end?**

- Correct: When the input ends, for example with Control+D. *The same happens at the end of a file.*
- Wrong: When the user presses Enter without typing anything. *That is an empty line, so the loop runs once more with an empty string.*
- Wrong: After the first line. *The loop goes through all lines, and it waits for the next one.*
- Wrong: When a line isn't a number. *Every line is a string. Only `parse` checks if it is a number.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. An adding machine

*Project*

Press **Start project** first. If you change nothing and check milestone 1: 6 of 6 tests fail: “Adds all lines”, “Adds many large numbers”, “Ignores empty lines and spaces”, “No numbers give 0”, “Prints the currency”, “The last line may end without a newline”.

#### Correct, all milestones: One function that can fail

```rs
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}
```

Check milestone 2 and the app should accept it: all 13 tests pass.

#### Wrong, milestone 1: Parse every line

```rs
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}
```

Check milestone 1 and the app should reject it: 2 of 6 tests fail: “Ignores empty lines and spaces”, “No numbers give 0”.

Why it is wrong: An empty string isn't a number, so `unwrap` panics at the first empty line.

#### Wrong, milestone 1: Stop at an empty line

```rs
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            break;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}
```

Check milestone 1 and the app should reject it: 1 of 6 tests fails: “Ignores empty lines and spaces”.

Why it is wrong: An empty line isn't the end of the input. More amounts can follow.

#### Wrong, milestone 1: Print a question first

```rs
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    println!("Type the amounts:");
    let mut sum = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}
```

Check milestone 1 and the app should reject it: 6 of 6 tests fail: “Adds all lines”, “Adds many large numbers”, “Ignores empty lines and spaces”, “No numbers give 0”, “Prints the currency”, “The last line may end without a newline”.

Why it is wrong: Another program that reads the output would find a line that isn't the total.

#### Wrong, milestone 1: Forget the Result

```rs
use std::env;
use std::io;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut sum = 0;
    for line in io::stdin().lines() {
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        sum += text.parse::<u32>().unwrap();
    }
    println!("total: {sum} {}", args[1]);
}
```

Check milestone 1 and the app should reject it: it does not compile, with error E0599.

Why it is wrong: `lines` returns a `Result` for each line, because reading can fail. It has no method `trim`.

#### Wrong, milestone 2: Skip empty lines before counting

```rs
use std::env;
use std::io;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    let mut sum = 0;
    let mut number = 0;
    for line in io::stdin().lines() {
        let line = line.unwrap();
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        number += 1;
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => {
                eprintln!("line {number}: not a number: {text}");
                process::exit(1);
            }
        }
    }
    println!("total: {sum} {}", args[1]);
}
```

Check milestone 2 and the app should reject it: 1 of 13 tests fails: “Counts empty lines too”.

Why it is wrong: The user looks for the line in a file, and an editor counts the empty ones too.

#### Wrong, milestone 2: Print the message with println!

```rs
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            println!("{error}");
            process::exit(1);
        }
    }
}
```

Check milestone 2 and the app should reject it: 5 of 13 tests fail: “Accepts only numbers that fit into a u32”, “Counts empty lines too”, “Names the wrong line”, “Shows the text without the spaces around it”, “Stops at the first wrong line”.

Why it is wrong: The message ends up where the total should be. With `> total.txt`, the user wouldn't see it.

#### Wrong, milestone 2: Forget the exit code

```rs
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => return Err(format!("line {number}: not a number: {text}")),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
        }
    }
}
```

Check milestone 2 and the app should reject it: 5 of 13 tests fail: “Accepts only numbers that fit into a u32”, “Counts empty lines too”, “Names the wrong line”, “Shows the text without the spaces around it”, “Stops at the first wrong line”.

Why it is wrong: The message is there, but for a script, the program was successful.

#### Wrong, milestone 2: Report the mistake and carry on

```rs
use std::env;
use std::io;
use std::process;

fn sum() -> Result<u32, String> {
    let mut sum = 0;
    for (index, line) in io::stdin().lines().enumerate() {
        let number = index + 1;
        let Ok(line) = line else {
            return Err(format!("line {number}: can't be read"));
        };
        let text = line.trim();
        if text.is_empty() {
            continue;
        }
        match text.parse::<u32>() {
            Ok(amount) => sum += amount,
            Err(_) => eprintln!("line {number}: not a number: {text}"),
        }
    }
    Ok(sum)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: adding_machine CURRENCY");
        process::exit(2);
    }
    match sum() {
        Ok(sum) => println!("total: {sum} {}", args[1]),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}
```

Check milestone 2 and the app should reject it: 5 of 13 tests fail: “Accepts only numbers that fit into a u32”, “Counts empty lines too”, “Names the wrong line”, “Shows the text without the spaces around it”, “Stops at the first wrong line”.

Why it is wrong: The program prints a total although a line is missing in it.

#### Running the finished program

With a correct answer in place, press **Run** with the arguments that are there, type the text below, and press **End input**.

```text
5
12
```

It should show:

```text
total: 17 EUR
```

### 14. Write a test

*Lesson*

**These are the tests of a function `double`, which contains only `n + 2`. Which of them pass?**

```rust
#[test]
fn doubles_2() {
    assert_eq!(double(2), 4);
}

#[test]
fn doubles_0() {
    assert_eq!(double(0), 0);
}

#[test]
fn gets_larger() {
    assert!(double(5) > 5);
}
```

- Correct: `doubles_2`. *2 + 2 is 4 as well. The test passes, although the function is wrong.*
- Correct: `gets_larger`. *`double(5)` is 7. This test asks for too little to find the mistake.*
- Wrong: `doubles_0`. *`double(0)` returns 2, so this test finds the mistake.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 15. Tests that can fail

*Lesson*

**In a cinema, children up to the age of 11 pay half. You want to find a wrong limit in `pays_half(age)`. Which two calls are the most useful?**

- Correct: `pays_half(11)`. *This is the last age that pays half. A `<` instead of `<=` shows up here.*
- Correct: `pays_half(12)`. *This is the first age that doesn't. A limit that is too high shows up here.*
- Wrong: `pays_half(5)`. *This is the easy middle. Nearly every version gets it right.*
- Wrong: `pays_half(40)`. *This is far away from the limit, so it doesn't find a small mistake.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 16. Write tests for a parking fee

*Exercise*

If you change nothing: there are no tests yet.

#### Correct: One test for each rule

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should accept it: every right version was accepted and every broken one was caught.

#### Wrong: Forget exactly 30 minutes

```rs
use exercise::parking_fee;

#[test]
fn a_short_stay_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(20), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should reject it: Broken version 1 was not caught.

Why it is wrong: A test with 20 minutes doesn't show whether the thirtieth minute is free.

#### Wrong: Forget the time after 30 minutes

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn an_hour_costs_3() {
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should reject it: Broken version 2 was not caught.

Why it is wrong: No test asks for a price between 31 and 59 minutes.

#### Wrong: Forget the full hours

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
}

#[test]
fn the_second_hour_costs_6() {
    assert_eq!(parking_fee(61), 6);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(350), 18);
    assert_eq!(parking_fee(400), 20);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should reject it: Broken version 3 was not caught.

Why it is wrong: 61 minutes are two started hours, but nobody asks about exactly 60 or 120.

#### Wrong: Test only full hours

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_hour_counts() {
    assert_eq!(parking_fee(120), 6);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should reject it: Broken version 4 was not caught.

Why it is wrong: For 60, 120 and 360 minutes, the free half hour makes no difference.

#### Wrong: Forget the maximum

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn six_hours_cost_18() {
    assert_eq!(parking_fee(360), 18);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}

#[test]
fn a_whole_day_is_allowed() {
    assert!(parking_fee(1440) > 0);
}
```

The app should reject it: Broken version 5 was not caught.

Why it is wrong: Without a test above six hours, the price could rise further.

#### Wrong: Forget the last price below the maximum

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(1440), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should reject it: Broken version 6 was not caught.

Why it is wrong: A test with 1440 minutes shows that there is a maximum, but not where it starts.

#### Wrong: Forget the panic

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1440), 20);
}
```

The app should reject it: Broken version 7 was not caught.

Why it is wrong: The last rule has no test at all.

#### Wrong: Forget the whole day

```rs
use exercise::parking_fee;

#[test]
fn half_an_hour_is_free() {
    assert_eq!(parking_fee(0), 0);
    assert_eq!(parking_fee(30), 0);
}

#[test]
fn after_that_the_first_hour_costs_3() {
    assert_eq!(parking_fee(31), 3);
    assert_eq!(parking_fee(60), 3);
}

#[test]
fn every_started_hour_counts() {
    assert_eq!(parking_fee(61), 6);
    assert_eq!(parking_fee(120), 6);
    assert_eq!(parking_fee(121), 9);
}

#[test]
fn a_day_costs_20_at_most() {
    assert_eq!(parking_fee(360), 18);
    assert_eq!(parking_fee(361), 20);
    assert_eq!(parking_fee(1400), 20);
}

#[test]
#[should_panic]
fn more_than_a_day_panics() {
    parking_fee(1441);
}
```

The app should reject it: Broken version 8 was not caught.

Why it is wrong: 1440 minutes are the last allowed value, but the largest value in these tests is 1400.

### 17. Unit tests and integration tests

*Lesson*

**A library has a public function `route`, which uses the private function `distance`. Connect each goal to what you need.**

- Test `distance` directly goes to: `mod tests` in the file of the function
- Test `route` as another program would use it goes to: A file in the folder `tests`
- Import `distance` in `mod tests` goes to: `use super::*;`
- Import `route` in the folder `tests` goes to: A `use` line with the name of the package

Why: A module inside the file can use private functions through `super`. A file in `tests` is another crate, so it uses the name of the package and sees only what is public.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 18. Use a library from crates.io

*Lesson*

**A project uses the library `tide-table`. Its `Cargo.toml` contains `tide-table = "2.3"`. Which statements are true?**

- Correct: In the code, a path to it starts with `tide_table::`. *The `-` becomes `_`.*
- Correct: Cargo may use version 2.5. *It is newer than 2.3, and the first number is the same.*
- Wrong: Cargo may use version 3.0. *The first number is different, so old code may not compile with it. You would have to change `Cargo.toml` yourself.*
- Wrong: Every build needs the internet. *Cargo keeps the library after the first download.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 19. Suggest a similar command

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Remember the smallest distance

In `src/lib.rs`:

```rs
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
```

In `Cargo.toml`:

```toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"
```

The app should accept it: all 8 tests pass.

#### Wrong: Forget the line in Cargo.toml

In `src/lib.rs`:

```rs
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
```

In `Cargo.toml`:

```toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
```

The app should reject it: it does not compile, with error E0432.

Why it is wrong: The compiler only knows the libraries that are in `Cargo.toml`.

#### Wrong: Take the first command that is close enough

In `src/lib.rs`:

```rs
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    for command in commands {
        if levenshtein(word, command) <= 2 {
            return Some(command.to_string());
        }
    }
    None
}
```

In `Cargo.toml`:

```toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"
```

The app should reject it: 2 of 8 tests fail: “A correct word is the closest”, “The closest command wins”.

Why it is wrong: A later command can be closer to the word.

#### Wrong: Use osa_distance

In `src/lib.rs`:

```rs
use strsim::osa_distance;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 3;
    for command in commands {
        let distance = osa_distance(word, command);
        if distance < smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
```

In `Cargo.toml`:

```toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"
```

The app should reject it: 1 of 8 tests fails: “A distance of 3 is too large”.

Why it is wrong: For this function, two swapped characters are a single change. In the task, they are two.

#### Wrong: Compare with <=

In `src/lib.rs`:

```rs
use strsim::levenshtein;

pub fn suggest(word: &str, commands: &[&str]) -> Option<String> {
    let mut closest = None;
    let mut smallest = 2;
    for command in commands {
        let distance = levenshtein(word, command);
        if distance <= smallest {
            smallest = distance;
            closest = Some(command.to_string());
        }
    }
    closest
}
```

In `Cargo.toml`:

```toml
[package]
name = "exercise"
version = "0.1.0"
edition = "2024"

[dependencies]
strsim = "0.11"
```

The app should reject it: 1 of 8 tests fails: “The first one wins if two are equally close”.

Why it is wrong: With `<=`, the last of two equally close commands wins.

### 20. cargo fmt and cargo clippy

*Lesson*

**Connect each question to the tool that answers it.**

- Does the code compile? goes to: `cargo build`
- Does the code do what it should? goes to: `cargo test`
- Can this code be simpler? goes to: `cargo clippy`
- Is every line indented as usual? goes to: `cargo fmt`

Why: `cargo fmt` looks only at the layout, and `cargo clippy` at how the code is written. Neither of them knows what the program should do. Only your tests check that.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 21. Doc comments

*Lesson*

**This is the signature of a function. Which doc comments help its users?**

```rust
pub fn remove_first(queue: &mut Vec<String>, count: usize)
```

- Correct: `/// Removes everything if count is larger than the queue.`. *The signature doesn't show what happens then.*
- Correct: `/// The order of the others stays the same.`. *This is a promise that users can rely on.*
- Wrong: `/// queue is a mutable reference to a Vec.`. *The signature already says so.*
- Wrong: `/// Uses a while loop.`. *That is how the function works inside. Users don't need it, and it can change.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 22. Clean up working code

*Exercise*

If you change nothing: 1 of 5 tests fails: “Walking time has a doc comment with an example”.

#### Correct: Two loops over elements

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should accept it: all 5 tests pass.

#### Wrong: Keep the &Vec parameter

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &Vec<String>, lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: it works, but the style is not there yet: clippy::ptr_arg.

Why it is wrong: A function that only reads the elements should take a slice. Then it works for arrays too.

#### Wrong: Keep a return at the end

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    return report;
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: it works, but the style is not there yet: clippy::needless_return.

Why it is wrong: The last expression of a function is its result, so `return` isn't needed there.

#### Wrong: Keep len() == 0

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.len() == 0 {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: it works, but the style is not there yet: clippy::len_zero.

Why it is wrong: `is_empty` says directly what you want to know.

#### Wrong: Keep an index loop

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for i in 0..lengths.len() {
        if lengths[i] > longest {
            longest = lengths[i];
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: it works, but the style is not there yet: clippy::needless_range_loop.

Why it is wrong: The index is used only to get the element, so go through the elements.

#### Wrong: Leave out the heading

````rs
/// Returns the length of the longest hike. Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: it works, but the style is not there yet: clippy::missing_panics_doc.

Why it is wrong: The comment mentions the panic, but without `# Panics`, readers and Clippy don't find it.

#### Wrong: Forget to format at the end

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

/// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
///
/// # Examples
///
/// ```
/// use exercise::walking_time;
///
/// assert_eq!(walking_time(1200), 30);
/// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time=0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: it works, but the style is not there yet: formatted.

Why it is wrong: The code is right, but one line was typed by hand and never formatted.

#### Wrong: Use an ordinary comment

````rs
/// Returns the length of the longest hike.
///
/// # Panics
///
/// Panics if `lengths` is empty.
pub fn longest(lengths: &[u32]) -> u32 {
    assert!(!lengths.is_empty(), "there are no hikes");
    let mut longest = lengths[0];
    for length in lengths {
        if *length > longest {
            longest = *length;
        }
    }
    longest
}

pub fn report(names: &[String], lengths: &[u32]) -> String {
    if names.is_empty() {
        return String::from("no hikes");
    }
    let mut report = String::new();
    for (i, name) in names.iter().enumerate() {
        report.push_str(&format!("{name}: {} m\n", lengths[i]));
    }
    report
}

// Returns the time for a hike in minutes, with 15 minutes for each started kilometre.
//
// # Examples
//
// ```
// use exercise::walking_time;
//
// assert_eq!(walking_time(1200), 30);
// ```
pub fn walking_time(metres: u32) -> u32 {
    let mut walked = 0;
    let mut time = 0;
    while walked < metres {
        walked += 1000;
        time += 15;
    }
    time
}
````

The app should reject it: 1 of 5 tests fails: “Walking time has a doc comment with an example”.

Why it is wrong: `//` is a note for people who read the source code. It doesn't appear in the documentation, and its example is never tested.

### 23. Quiz: crates and tests

*Quiz*

The pass mark is 8 of 10. Get more than 2 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **A library contains this module. Which lines compile in the `main` of the program that uses it, after `use harbour::berths::Berth;`?**
   
   ```rust
   pub struct Berth {
       pub number: u32,
       boat: Option<String>,
   }
   
   impl Berth {
       pub fn new(number: u32) -> Self {
           Self { number, boat: None }
       }
   
       fn clear(&mut self) {
           self.boat = None;
       }
   }
   ```
   
   - Correct: `let berth = Berth::new(4);`. *`new` is public, and it may use the private field, because it is in the same module.*
   - Correct: `println!("{}", Berth::new(4).number);`. *The field `number` has its own `pub`.*
   - Wrong: `let berth = Berth { number: 4, boat: None };`. *You would have to write the private field `boat`, and that is only possible inside the module.*
   - Wrong: `Berth::new(4).clear();`. *The type is public, but the method has no `pub`.*

2. **A program doesn't compile. Connect each cause to the repair.**
   
   - The file `src/tide.rs` exists, but nothing in it is found goes to: Write `mod tide;` in the crate root
   - `boats.rs` calls `tide::is_high`, and `tide` isn't found there goes to: Write `use crate::tide;` in `boats.rs`
   - `main.rs` can't find a module of the library goes to: Start the path with the name of the package
   - The function is found, but it is private goes to: Write `pub` in front of the function
   
   Why: The compiler reads only files that a `mod` line names. A path starts in the module where it is, unless it starts with `crate::`. The library and the program are two crates. And in every module, everything is private without `pub`.

3. **A package contains a library and a program. Which statements are true?**
   
   - Correct: Integration tests can call the public functions in `src/lib.rs`. *They use the library from outside, as the program does.*
   - Correct: Integration tests can't call the functions in `src/main.rs`. *The program isn't a library, so nobody can import anything from it.*
   - Wrong: `src/main.rs` can use the private functions of `src/lib.rs`. *They are two crates. The program sees only what is public.*
   - Wrong: `src/main.rs` needs `mod` lines for the modules of the library. *Then the files would be compiled a second time, as part of the program. A `use` line with the name of the package is enough.*

4. **A program starts with `let args: Vec<String> = env::args().collect();`. You start it with `cargo run -- send "see you soon" 3`. Which statements are true?**
   
   - Correct: `args[2]` is `see you soon`. *The quotes keep the three words together, and `args[0]` is the program.*
   - Correct: `args.get(4)` is `None`. *The last index is 3.*
   - Wrong: `args[3] + 1` is 4. *Every argument is a `String`. You need `parse` before you can calculate with it.*
   - Wrong: `match args[1] { "send" => ... }` compiles. *The value is a `String`, and the pattern is a `&str`. Use `args[1].as_str()`.*

5. **This is the end of a program. A script starts it with `backup > log.txt && echo saved`. What happens if `run` returns an error?**
   
   ```rust
   if let Err(error) = run() {
       println!("{error}");
   }
   ```
   
   - Correct: The message ends up in `log.txt`, and the script prints `saved`. *`println!` writes to the standard output, and the exit code is 0. It should be `eprintln!`, followed by `process::exit(1)`.*
   - Wrong: The message appears on the screen, and the script prints nothing. *That would need `eprintln!` and an exit code other than 0.*
   - Wrong: The program panics. *Nothing here panics. The error is just printed.*
   - Wrong: The exit code is 1, because `run` returned an `Err`. *Only an `Err` that `main` itself returns does that. Here, `main` handles it and ends normally.*

6. **`discount(age)` should return 50 up to the age of 12, and otherwise 0. The code says `age < 12`. Which tests find the mistake?**
   
   - Correct: `assert_eq!(discount(12), 50);`. *12 is the last age with a discount, and here the function returns 0.*
   - Correct: `for age in 0..=12 { assert_eq!(discount(age), 50); }`. *The last iteration tries 12.*
   - Wrong: `assert_eq!(discount(13), 0);`. *13 is right even with the mistake. It would find a limit that is too high.*
   - Wrong: `assert_eq!(discount(12), discount(12));`. *This compares the function with itself, so it can't fail.*

7. **Which statements about tests are true?**
   
   - Correct: `mod tests` in `src/lib.rs` can test private functions. *It is inside the same module, and `use super::*;` imports them.*
   - Correct: A test with `#[should_panic]` fails if nothing panics. *It passes only if the code in it panics.*
   - Wrong: The finished program contains the tests in `mod tests`. *With `#[cfg(test)]`, the module is compiled only for testing.*
   - Wrong: A file in the folder `tests` needs `use super::*;`. *It is a crate of its own. It needs a `use` line with the name of the package.*

8. **You run `cargo add sun-times`. Then you write `let time = day.sunrise();`, but the compiler finds no method `sunrise`. On docs.rs, you see that it belongs to the trait `SunTimes`. What is missing?**
   
   - Correct: `use sun_times::SunTimes;`. *You can call the methods of a trait only after you have imported it. The `-` in the name becomes `_`.*
   - Wrong: `mod sun_times;`. *`mod` is for your own files. Cargo finds a library through `Cargo.toml`.*
   - Wrong: `use crate::SunTimes;`. *`crate::` starts in your own crate, and the trait is in another one.*
   - Wrong: `cargo run`, because only that downloads the library. *The compiler has the library already. Otherwise, the message would say that it can't find the crate.*

9. **From *Collections*: `count` is a `HashMap<String, u32>` that contains only the entry `tea` with 2. What does it contain after these lines?**
   
   ```rust
   for drink in ["tea", "water", "tea"] {
       *count.entry(drink.to_string()).or_insert(1) += 1;
   }
   ```
   
   - Correct: `tea` with 4 and `water` with 2. *`or_insert` inserts 1 for `water`, and then 1 is added. To count, it should be `or_insert(0)`.*
   - Wrong: `tea` with 4 and `water` with 1. *That would be the result with `or_insert(0)`. Here, a new entry starts at 1, and `+= 1` follows.*
   - Wrong: `tea` with 2 and `water` with 1. *`or_insert` returns a mutable reference to the value, so `*... += 1` changes the map in every iteration.*
   - Wrong: `tea` with 3 and `water` with 2. *`tea` appears twice in the array.*

10. **From *Errors*: a function returns a `Result<u32, LoadError>`. It contains the line `let text = fs::read_to_string(path)?;`. What does the `?` need here?**
   
   - Correct: An `impl From<io::Error> for LoadError`. *`?` converts the error to the error type of the function, and `From` tells it how.*
   - Wrong: An `impl From<LoadError> for io::Error`. *This is the wrong direction. The function starts with an `io::Error` and returns a `LoadError`.*
   - Wrong: An `impl fmt::Display for LoadError`. *That is only for printing the error.*
   - Wrong: Nothing, because `?` works with every error type. *Without the conversion, the compiler reports that `?` couldn't convert the error.*

### 24. A task tracker

*Project*

Press **Start project** first. If you change nothing and check milestone 1: the code compiles, but the tests cannot use it (other_code_cannot_change_the_fields, E0432).

#### Correct, all milestones: Every layer has one job

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

In `src/main.rs`:

```rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
```

In `tests/mine.rs`:

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 5 and the app should accept it: all 32 tests pass.

#### Wrong, milestone 1: Forget the number 0

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}
```

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “Complete needs an existing number”.

Why it is wrong: `number - 1` overflows for 0, and the program panics.

#### Wrong, milestone 1: Check the text before trimming

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        let text = text.trim();
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}
```

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “Add needs a text”.

Why it is wrong: A text with three spaces isn't empty, but nothing is left of it after trimming.

#### Wrong, milestone 1: Complete a task twice

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}
```

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “Complete works only once”.

Why it is wrong: The second call should say that the task is already done.

#### Wrong, milestone 1: Forget the pub in lib.rs

In `src/lib.rs`:

```rs
mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}
```

Check milestone 1 and the app should reject it: the code compiles, but the tests cannot use it (E0603, E0603).

Why it is wrong: The module exists, but nobody outside of the library can use it.

#### Wrong, milestone 1: Make the fields public

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    pub tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }
}
```

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “Other code cannot change the fields”.

Why it is wrong: Other code could then add an empty task without `add`.

#### Wrong, milestone 2: Pass on the error of add

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            list.add(text)?;
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

Check milestone 2 and the app should reject it: 1 of 17 tests fails: “From text needs a text in every line”.

Why it is wrong: The user wants to know which line of the file is wrong. `NoText` doesn't say that.

#### Wrong, milestone 2: Skip wrong lines

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                continue;
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                { let last = list.tasks.len(); list.complete(last)?; }
            }
        }
        Ok(list)
    }
}
```

Check milestone 2 and the app should reject it: 2 of 17 tests fail: “From text names the first wrong line”, “From text needs a text in every line”.

Why it is wrong: The list would be saved without them later, and a task would be lost.

#### Wrong, milestone 2: Count the lines from 0

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(index));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(index));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

Check milestone 2 and the app should reject it: 2 of 17 tests fail: “From text names the first wrong line”, “From text needs a text in every line”.

Why it is wrong: An editor shows the first line as line 1.

#### Wrong, milestone 2: Lose the marks

In `src/lib.rs`:

```rs
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
        }
        Ok(list)
    }
}
```

Check milestone 2 and the app should reject it: 3 of 17 tests fail: “From text reads every line”, “From text returns a list that works”, “Unusual texts survive”.

Why it is wrong: All tasks are open again after loading.

#### Wrong, milestone 3: Test only an empty string

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 1 was not caught.

Why it is wrong: `add("")` returns the right error, but a text with only spaces gets through.

#### Wrong, milestone 3: Forget texts with a newline

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 2 was not caught.

Why it is wrong: No test calls `add` with two lines.

#### Wrong, milestone 3: Complete only the first task

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The first one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(1).unwrap();
    list
}

#[test]
fn complete_marks_the_first_task() {
    assert_eq!(three_tasks().lines()[0], "1 [x] buy rope");
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(1), Err(TaskError::AlreadyDone(1)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[x] buy rope\n[ ] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 3 was not caught.

Why it is wrong: With the number 1, the first open task happens to be the right one.

#### Wrong, milestone 3: Forget the second call of complete

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 4 was not caught.

Why it is wrong: No test completes the same task twice.

#### Wrong, milestone 3: Forget the number 0

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    assert_eq!(three_tasks().complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 5 was not caught.

Why it is wrong: A number that is too large isn't the only wrong number.

#### Wrong, milestone 3: Test to_text only with open tasks

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    assert_eq!(list.to_text(), "[ ] buy rope\n");
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}

#[test]
fn an_empty_line_is_not_a_task() {
    let result = TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 6 was not caught.

Why it is wrong: Then nobody notices that the marks are missing.

#### Wrong, milestone 3: Forget empty lines

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_the_first_wrong_line() {
    let result = TaskList::from_text("[ ] buy rope\ncall Ada\n");
    assert_eq!(result, Err(TaskError::WrongLine(2)));
}
```

Check milestone 3 and the app should reject it: Broken version 7 was not caught.

Why it is wrong: The wrong lines in these tests all contain something.

#### Wrong, milestone 3: Ask only whether there is an error

```rs
use task_tracker::tasks::{TaskError, TaskList};

/// A list with three tasks. The second one is done.
fn three_tasks() -> TaskList {
    let mut list = TaskList::new();
    list.add("buy rope").unwrap();
    list.add("call Ada").unwrap();
    list.add("paint the door").unwrap();
    list.complete(2).unwrap();
    list
}

#[test]
fn complete_marks_only_this_task() {
    assert_eq!(
        three_tasks().lines(),
        ["1 [ ] buy rope", "2 [x] call Ada", "3 [ ] paint the door"]
    );
}

#[test]
fn a_task_needs_a_text() {
    let mut list = TaskList::new();
    assert_eq!(list.add(""), Err(TaskError::NoText));
    assert_eq!(list.add("   "), Err(TaskError::NoText));
}

#[test]
fn a_task_has_only_one_line() {
    let mut list = TaskList::new();
    assert_eq!(list.add("buy\nrope"), Err(TaskError::SeveralLines));
}

#[test]
fn wrong_numbers_are_errors() {
    let mut list = three_tasks();
    assert_eq!(list.complete(0), Err(TaskError::NoSuchTask(0)));
    assert_eq!(list.complete(4), Err(TaskError::NoSuchTask(4)));
}

#[test]
fn a_task_can_be_completed_only_once() {
    assert_eq!(three_tasks().complete(2), Err(TaskError::AlreadyDone(2)));
}

#[test]
fn the_text_contains_every_task() {
    let text = "[ ] buy rope\n[x] call Ada\n[ ] paint the door\n";
    assert_eq!(three_tasks().to_text(), text);
    let list = TaskList::from_text(text).unwrap();
    assert_eq!(list.lines(), three_tasks().lines());
}

#[test]
fn from_text_reports_a_wrong_line() {
    assert!(TaskList::from_text("[ ] buy rope\ncall Ada\n").is_err());
}

#[test]
fn an_empty_line_is_not_a_task() {
    assert!(TaskList::from_text("[ ] buy rope\n\n[ ] call Ada\n").is_err());
}
```

Check milestone 3 and the app should reject it: Broken version 8 was not caught.

Why it is wrong: `is_err` doesn't check the number of the line.

#### Wrong, milestone 4: Treat every error like a missing file

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            let _ = error;
            return Ok(TaskList::new());
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

Check milestone 4 and the app should reject it: 1 of 25 tests fails: “Load reports a file that cannot be read”.

Why it is wrong: If the file exists but can't be read, the user sees an empty list. The next `save` would delete all tasks.

#### Wrong, milestone 4: Return an error for a missing file

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

Check milestone 4 and the app should reject it: 1 of 25 tests fails: “Load without a file returns an empty list”.

Why it is wrong: The first time somebody uses the program, there is no file yet.

#### Wrong, milestone 4: Forget one From

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

Check milestone 4 and the app should reject it: it does not compile, with error E0277.

Why it is wrong: `?` can't convert a `TaskError` to a `StorageError` without it.

#### Wrong, milestone 4: Look for tasks in the wrong place

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

Check milestone 4 and the app should reject it: it does not compile, with error E0432, E0308.

Why it is wrong: In `src/storage.rs`, a path without `crate::` starts in the module `storage`.

#### Wrong, milestone 5: Forget to save

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

In `src/main.rs`:

```rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
```

Check milestone 5 and the app should reject it: 2 of 32 tests fail: “Add saves a task”, “Done marks a task”.

Why it is wrong: Everything works, but the next start of the program doesn't know about it.

#### Wrong, milestone 5: Print messages with println!

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

In `src/main.rs`:

```rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    println!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
```

Check milestone 5 and the app should reject it: 4 of 32 tests fail: “A damaged file stays as it is”, “A file that cannot be read is an error”, “Mistakes have the message of the library”, “Wrong arguments have a message”.

Why it is wrong: `cargo run -- list > today.txt` would write the message to the file, and the user wouldn't see it.

#### Wrong, milestone 5: Print the error with {:?}

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

In `src/main.rs`:

```rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&format!("{error:?}")),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
```

Check milestone 5 and the app should reject it: 2 of 32 tests fail: “A damaged file stays as it is”, “Mistakes have the message of the library”.

Why it is wrong: The user sees `Task(NoSuchTask(7))` instead of a sentence.

#### Wrong, milestone 5: Start with an empty list after an error

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

In `src/main.rs`:

```rs
use std::env;
use std::process;
use task_tracker::storage;
use task_tracker::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE).unwrap_or(task_tracker::tasks::TaskList::new());
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
```

Check milestone 5 and the app should reject it: 2 of 32 tests fail: “A damaged file stays as it is”, “A file that cannot be read is an error”.

Why it is wrong: One wrong line in the file, and the next `add` deletes all tasks.

#### Wrong, milestone 5: Use crate:: in main.rs

In `src/lib.rs`:

```rs
pub mod storage;
pub mod tasks;
```

In `src/tasks.rs`:

```rs
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NoText,
    SeveralLines,
    NoSuchTask(usize),
    AlreadyDone(usize),
    WrongLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TaskError::NoText => write!(f, "a task needs a text"),
            TaskError::SeveralLines => write!(f, "a task must fit on one line"),
            TaskError::NoSuchTask(number) => write!(f, "there is no task {number}"),
            TaskError::AlreadyDone(number) => write!(f, "task {number} is already done"),
            TaskError::WrongLine(number) => write!(f, "line {number} is not a task"),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Task {
    text: String,
    done: bool,
}

impl Task {
    fn line(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {}", self.text)
    }
}

#[derive(Debug, PartialEq)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    pub fn add(&mut self, text: &str) -> Result<(), TaskError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(TaskError::NoText);
        }
        if text.contains('\n') {
            return Err(TaskError::SeveralLines);
        }
        self.tasks.push(Task {
            text: text.to_string(),
            done: false,
        });
        Ok(())
    }

    pub fn complete(&mut self, number: usize) -> Result<(), TaskError> {
        if number == 0 || number > self.tasks.len() {
            return Err(TaskError::NoSuchTask(number));
        }
        let task = &mut self.tasks[number - 1];
        if task.done {
            return Err(TaskError::AlreadyDone(number));
        }
        task.done = true;
        Ok(())
    }

    pub fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, task) in self.tasks.iter().enumerate() {
            lines.push(format!("{} {}", index + 1, task.line()));
        }
        lines
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for task in &self.tasks {
            text.push_str(&task.line());
            text.push('\n');
        }
        text
    }

    pub fn from_text(text: &str) -> Result<Self, TaskError> {
        let mut list = Self::new();
        for (index, line) in text.lines().enumerate() {
            let number = index + 1;
            let done = line.starts_with("[x] ");
            let rest = if done {
                line.strip_prefix("[x] ")
            } else {
                line.strip_prefix("[ ] ")
            };
            let Some(text) = rest else {
                return Err(TaskError::WrongLine(number));
            };
            if list.add(text).is_err() {
                return Err(TaskError::WrongLine(number));
            }
            if done {
                list.complete(number)?;
            }
        }
        Ok(list)
    }
}
```

In `src/storage.rs`:

```rs
use crate::tasks::{TaskError, TaskList};
use std::fmt;
use std::fs;
use std::io;

#[derive(Debug)]
pub enum StorageError {
    Io(io::Error),
    Task(TaskError),
}

impl From<io::Error> for StorageError {
    fn from(error: io::Error) -> Self {
        StorageError::Io(error)
    }
}

impl From<TaskError> for StorageError {
    fn from(error: TaskError) -> Self {
        StorageError::Task(error)
    }
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            StorageError::Io(error) => write!(f, "{error}"),
            StorageError::Task(error) => write!(f, "{error}"),
        }
    }
}

pub fn load(path: &str) -> Result<TaskList, StorageError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(TaskList::new());
            }
            return Err(StorageError::from(error));
        }
    };
    let list = TaskList::from_text(&text)?;
    Ok(list)
}

pub fn save(path: &str, list: &TaskList) -> io::Result<()> {
    fs::write(path, list.to_text())
}
```

In `src/main.rs`:

```rs
use std::env;
use std::process;
use crate::storage;
use crate::storage::StorageError;

const FILE: &str = "tasks.txt";

enum Command {
    Add(String),
    List,
    Done(usize),
}

fn parse_command(args: &[String]) -> Result<Command, String> {
    let usage = String::from("commands: add TEXT, list, done NUMBER");
    let Some(name) = args.first() else {
        return Err(usage);
    };
    if name == "list" && args.len() == 1 {
        return Ok(Command::List);
    }
    if args.len() != 2 {
        return Err(usage);
    }
    match name.as_str() {
        "add" => Ok(Command::Add(args[1].clone())),
        "done" => match args[1].parse::<usize>() {
            Ok(number) => Ok(Command::Done(number)),
            Err(_) => Err(format!("not a number: {}", args[1])),
        },
        _ => Err(usage),
    }
}

fn run(command: Command) -> Result<(), StorageError> {
    let mut list = storage::load(FILE)?;
    match command {
        Command::Add(text) => list.add(&text)?,
        Command::Done(number) => list.complete(number)?,
        Command::List => {
            for line in list.lines() {
                println!("{line}");
            }
            return Ok(());
        }
    }
    storage::save(FILE, &list)?;
    Ok(())
}

fn fail(message: &str) {
    eprintln!("{message}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match parse_command(&args[1..]) {
        Ok(command) => {
            if let Err(error) = run(command) {
                match error {
                    StorageError::Io(error) => fail(&format!("{FILE}: {error}")),
                    StorageError::Task(error) => fail(&error.to_string()),
                }
            }
        }
        Err(message) => fail(&message),
    }
}
```

Check milestone 5 and the app should reject it: it does not compile, with error E0432.

Why it is wrong: In `src/main.rs`, `crate` means the program. The modules are in the library.

#### Running the finished program

With a correct answer in place, press **Run** with the arguments that are there. It should show:

```text

```

## Traits and generics

### 1. Write a trait

*Lesson*

**A program contains this trait and `struct Bus { seats: u32 }`. What has to be in `impl Travel for Bus`?**

```rust
trait Travel {
    fn price(&self, stops: u32) -> u32;
    fn name(&self) -> String;
}
```

- Correct: `price`, with a body. *The trait has only the signature, so each type writes the body.*
- Correct: `name`, with a body. *Every method of the trait has to be there, or you get the error E0046.*
- Wrong: The field `seats`. *Fields belong in the `struct`. A trait lists methods, and it doesn't know the fields of a type.*
- Wrong: Only the methods that the program calls. *The compiler checks the whole list, even if nobody calls a method.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Default methods

*Lesson*

**The trait `Visit` from above gets another default method:**

```rust
fn is_long(&self) -> bool {
    self.minutes() > 45
}
```

What is true?

- Correct: The program still compiles without any other change. *Both types get `is_long` from the trait.*
- Correct: `Museum { rooms: 6 }.is_long()` is `true`. *The default method calls the `minutes` of `Museum`, which returns 60.*
- Wrong: Every type now has to implement `is_long`. *That is only the case for methods without a body.*
- Wrong: `is_long` could read `self.rooms` directly. *A trait doesn't know the fields. It only knows the methods in its own list.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 3. Which method runs?

*Predict*

**What does this program print?**

- Correct: `clock: beep` and `ship: toot`. *`ring` calls the `sound` of the type that it was called on.*
- Wrong: `clock: beep` and `ship: beep`. *`ring` is in the trait, but does that mean that it calls the `sound` of the trait?*
- Wrong: `clock: toot` and `ship: toot`. *`toot` is in the `impl` for one type. Does the other type use it?*
- Wrong: Nothing, because `Ship` has two methods called `sound`. *Look at the `impl` for `Ship`. What does it do with the default method?*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
clock: beep
ship: toot
```

### 4. Write a trait for things to rent

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Default methods for what is the same

```rs
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Forget the free days

```rs
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * days;
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}
```

The app should reject it: 2 of 5 tests fail: “Offer for a bike and a canoe”, “Other types get the default methods”.

Why it is wrong: The price has to leave out every seventh day.

#### Wrong: Use the fixed deposit in the offer

```rs
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, 50)
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}
```

The app should reject it: 2 of 5 tests fail: “Offer for a bike and a canoe”, “Offer uses the deposit of the type”.

Why it is wrong: `offer` has to call `deposit`, because a type can replace it. A canoe costs 200, and the offer says 50.

#### Wrong: Keep the usual deposit for a canoe

```rs
pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }
}
```

The app should reject it: 2 of 5 tests fail: “Canoe has a name a price and its own deposit”, “Offer for a bike and a canoe”.

Why it is wrong: The `impl` for `Canoe` has to replace the default method.

### 5. Generic functions

*Lesson*

**Which functions compile?**

- Correct: `fn first<T>(a: T, b: T) -> T { a }`. *It only returns one of the values. That works for every type, so no bound is needed. The other value is dropped.*
- Correct: `fn same<T: PartialEq>(a: T, b: T) -> bool { a == b }`. *`==` needs `PartialEq`, and the bound asks for it.*
- Wrong: `fn same<T>(a: T, b: T) -> bool { a == b }`. *Not every type can be compared with `==`, and nothing in the signature asks for it.*
- Wrong: `fn show<T: PartialOrd>(a: T) { println!("{a}"); }`. *`{}` needs the trait `Display`. A type with `PartialOrd` doesn't always have it.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 6. Trait bounds

*Lesson*

**`Car` and `Parcel` implement `Weight`, and `car` and `parcel` are one of each. Which calls compile?**

```rust
fn total<T: Weight>(items: &[T]) -> u32 { /* ... */ }
fn both(a: &impl Weight, b: &impl Weight) -> u32 { /* ... */ }
```

- Correct: `both(&car, &parcel)`. *Each `impl Weight` can be a type of its own.*
- Correct: `total(&[parcel])`. *`T` is `Parcel` in this call.*
- Wrong: `total(&[car, parcel])`. *All elements of an array have the same type, and `T` is only one type.*
- Wrong: `both(&car, &7)`. *Nobody has implemented `Weight` for an integer.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 7. Write functions for any type

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Three functions, three kinds of bounds

```rs
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn without_repeats<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut result = Vec::new();
    for item in items {
        if !result.contains(item) {
            result.push(item.clone());
        }
    }
    result
}

pub fn joined<T: Display>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Ask for Ord

```rs
use std::fmt::Display;

pub fn limit<T: Ord>(value: T, low: T, high: T) -> T {
    value.max(low).min(high)
}

pub fn without_repeats<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut result = Vec::new();
    for item in items {
        if !result.contains(item) {
            result.push(item.clone());
        }
    }
    result
}

pub fn joined<T: Display>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0277, E0277, E0277, E0277).

Why it is wrong: `f64` has no `Ord`, so this function rejects floating-point numbers. `<` and `>` need only `PartialOrd`.

#### Wrong: Compare only with the item before

```rs
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn without_repeats<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut result: Vec<T> = Vec::new();
    for item in items {
        if result.last() != Some(item) {
            result.push(item.clone());
        }
    }
    result
}

pub fn joined<T: Display>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            text.push_str(separator);
        }
        text.push_str(&item.to_string());
    }
    text
}
```

The app should reject it: 2 of 6 tests fail: “Without repeats keeps the first of each”, “Without repeats with other types”.

Why it is wrong: In `[3, 1, 3]`, the second 3 isn't next to the first one, but it is a repeat too.

#### Wrong: Add the separator after every item

```rs
use std::fmt::Display;

pub fn limit<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

pub fn without_repeats<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut result = Vec::new();
    for item in items {
        if !result.contains(item) {
            result.push(item.clone());
        }
    }
    result
}

pub fn joined<T: Display>(items: &[T], separator: &str) -> String {
    let mut text = String::new();
    for item in items {
        text += &format!("{item}{separator}");
    }
    text
}
```

The app should reject it: 2 of 6 tests fail: “Joined puts the separator between the items”, “Joined with other types”.

Why it is wrong: The separator belongs between two items, and not after the last one.

### 8. Generic structs

*Lesson*

**You write a type `Shelf<T>`. Its method `count` returns the number of elements, and `print_all` prints each one with `{}`. Which of these is best?**

- Correct: `count` in `impl<T> Shelf<T>`, and `print_all` in `impl<T: Display> Shelf<T>`. *A shelf with values that can't be printed can still count them.*
- Wrong: Both in `impl<T: Display> Shelf<T>`. *That compiles, but then `count` doesn't exist for a type without `Display`, although it doesn't need it.*
- Wrong: Both in `impl<T> Shelf<T>`. *`print_all` doesn't compile there, because `T` could be a type without `Display`.*
- Wrong: Both in `impl Shelf<T>`. *The parameter `T` isn't declared there.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 9. Default values

*Lesson*

**For which of these is the derived `Default` a good choice?**

- Correct: The number of visitors for each hour of a day that has just begun. *0 visitors is a good start.*
- Correct: An empty shopping basket with a `Vec` of items. *The derived default is an empty `Vec`.*
- Wrong: The settings of a printer, with the number of copies. *0 copies would print nothing. Write the `impl` by hand, with 1.*
- Wrong: A rectangle whose sides must never be 0. *The derived default would break that rule.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Write a history with undo

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Two blocks, one with a bound

```rs
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}
```

The app should accept it: all 7 tests pass.

#### Wrong: Derive Default

```rs
#[derive(Default)]
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0277).

Why it is wrong: The derived `default` sets the limit to 0, because that is the default of a `usize`. It also asks for `T: Default`.

#### Wrong: Ignore new values if the history is full

```rs
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() < self.limit {
            self.entries.push(value);
        }
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}
```

The app should reject it: 6 of 7 tests fail: “Contains looks at the values that are left”, “Default has room for 10”, “History works for a type without traits”, “Push after undo has room again”, “Push and latest”, “Push removes the oldest value if the history is full”.

Why it is wrong: The oldest value has to go, and not the new one.

#### Wrong: Put the bound on every method

```rs
pub struct History<T> {
    entries: Vec<T>,
    limit: usize,
}

impl<T: PartialEq> History<T> {
    pub fn new(limit: usize) -> Self {
        Self {
            entries: Vec::new(),
            limit,
        }
    }

    pub fn push(&mut self, value: T) {
        if self.entries.len() == self.limit {
            self.entries.remove(0);
        }
        self.entries.push(value);
    }

    pub fn latest(&self) -> Option<&T> {
        self.entries.last()
    }

    pub fn undo(&mut self) -> Option<T> {
        self.entries.pop()
    }
}

impl<T: PartialEq> History<T> {
    pub fn contains(&self, value: &T) -> bool {
        self.entries.contains(value)
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(10)
    }
}
```

The app should reject it: it does not compile, with error E0599.

Why it is wrong: `push` and `undo` don't compare anything. With the bound, nobody can use the history for a type without `PartialEq`.

### 11. Put your own types in order

*Lesson*

**What is the order after `cards.sort()`?**

```rust
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Card {
    colour: String,
    number: u32,
}
```

- Correct: By colour from A to Z, and cards of the same colour by number. *The fields are compared from top to bottom.*
- Wrong: By number, and cards with the same number by colour. *For that, `number` would have to be the first field.*
- Wrong: Only by colour. Cards of the same colour stay as they were. *If the first field is equal, the derived order looks at the next one.*
- Wrong: It doesn't compile, because the two fields have different types. *`colour` is compared with `colour`, and `number` with `number`. Their types can be different.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 12. Sort a league table

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: One order for the type

```rs
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goal_difference: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goal_difference.cmp(&self.goal_difference))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}
```

The app should accept it: all 3 tests pass.

#### Wrong: Derive the order

```rs
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goal_difference: i32,
}





pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}
```

The app should reject it: 3 of 3 tests fail: “Place starts at 1”, “Team compares points then goal difference then the name”, “Top returns the first teams in order”.

Why it is wrong: `derive` compares the names first, and it puts the smallest number of points first.

#### Wrong: Forget the name

```rs
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goal_difference: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goal_difference.cmp(&self.goal_difference))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    if n < sorted.len() {
        sorted[..n].to_vec()
    } else {
        sorted
    }
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}
```

The app should reject it: 2 of 3 tests fail: “Team compares points then goal difference then the name”, “Top returns the first teams in order”.

Why it is wrong: Two teams with the same points and the same goal difference would be equal for `cmp`, but not for `==`.

#### Wrong: Take n teams from a shorter list

```rs
use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    pub name: String,
    pub points: u32,
    pub goal_difference: i32,
}

impl Ord for Team {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .points
            .cmp(&self.points)
            .then(other.goal_difference.cmp(&self.goal_difference))
            .then(self.name.cmp(&other.name))
    }
}

impl PartialOrd for Team {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn top(teams: &[Team], n: usize) -> Vec<Team> {
    let mut sorted = teams.to_vec();
    sorted.sort();
    sorted[..n].to_vec()
}

pub fn place(teams: &[Team], name: &str) -> Option<usize> {
    let sorted = top(teams, teams.len());
    for (i, team) in sorted.iter().enumerate() {
        if team.name == name {
            return Some(i + 1);
        }
    }
    None
}
```

The app should reject it: 1 of 3 tests fails: “Top returns the first teams in order”.

Why it is wrong: A slice panics if it ends after the last element.

### 13. Your trait or your type

*Lesson*

**`Boat` and the trait `Describe` are your own. Which of these does the compiler allow?**

- Correct: `impl Describe for f64`. *The trait is yours, so the type can come from anywhere.*
- Correct: `impl fmt::Display for Boat`. *The type is yours, so the trait can come from anywhere.*
- Wrong: `impl Default for bool`. *Neither the trait nor the type is yours. This one even exists already.*
- Wrong: `impl fmt::Display for Vec<Boat>`. *`Boat` is yours, but the type here is `Vec`. You need a type of your own around it.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 14. Operators for your own types

*Lesson*

**`Metres`, `Seconds` and `Speed` are three types of your own. `metres / seconds` should give a `Speed`. What does the `impl` look like?**

- Correct: `impl Div<Seconds> for Metres` with `type Output = Speed;`. *`Metres` is on the left, `Seconds` on the right, and `Output` is the type of the result.*
- Wrong: `impl Div<Metres> for Seconds` with `type Output = Speed;`. *That is for `seconds / metres`. The type on the left comes after `for`.*
- Wrong: `impl Div<Speed> for Metres` with `type Output = Seconds;`. *That is for `metres / speed`.*
- Wrong: It isn't possible, because all three types have to be the same. *Only the short form `impl Div for Metres` has the same type on both sides.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 15. Write a type for money

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432, E0599, E0599, E0599, E0599, E0599, E0599).

#### Correct: A small type with the usual operators

```rs
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Forget the leading zero

```rs
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}
```

The app should reject it: 2 of 5 tests fail: “Euros and cents turn a number into money”, “Money prints euros and two digits for the cents”.

Why it is wrong: `Money(405)` would be printed as `4.5`, which looks like 4.50.

#### Wrong: Return a u32 from the multiplication

```rs
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = u32;

    fn mul(self, times: u32) -> u32 {
        self.0 * times
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self * 100)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0308, E0277, E0277).

Why it is wrong: The result is an amount of money again, so `Output` has to be `Money`.

#### Wrong: Treat euros like cents

```rs
use std::fmt;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Money(pub u32);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}.{:02}", self.0 / 100, self.0 % 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Mul<u32> for Money {
    type Output = Money;

    fn mul(self, times: u32) -> Money {
        Money(self.0 * times)
    }
}

pub trait ToMoney {
    fn euros(self) -> Money;
    fn cents(self) -> Money;
}

impl ToMoney for u32 {
    fn euros(self) -> Money {
        Money(self)
    }

    fn cents(self) -> Money {
        Money(self)
    }
}
```

The app should reject it: 1 of 5 tests fails: “Euros and cents turn a number into money”.

Why it is wrong: A euro has 100 cents.

### 16. Trait objects

*Lesson*

**`load` is a `Vec<Box<dyn Weight>>` with cars and barrels. What is true?**

- Correct: `load.push(Box::new(Barrel { litres: 50 }))` compiles. *`Barrel` has the trait `Weight`, so its box can become a `Box<dyn Weight>`.*
- Correct: `load[0].kg()` compiles. *`kg` is in the trait, so every element has it.*
- Wrong: `load[0].seats` compiles if the first element is a car. *The compiler only knows that the element has the trait `Weight`. It doesn't look at the value.*
- Wrong: `load.push(Box::new(7))` compiles. *An integer has no `impl Weight` here.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 17. Two ways to call a method

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
980
35
980
35
```

### 18. Build a chain of filters

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: A list of trait objects

```rs
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Give every filter the original text

```rs
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(text);
    }
    result
}
```

The app should reject it: 3 of 5 tests fail: “Build knows three names”, “Run applies the filters in order”, “Run works with filters from elsewhere”.

Why it is wrong: Each filter has to work on the result of the one before. Here, only the last one has an effect.

#### Wrong: Leave out unknown names

```rs
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::new(),
            })),
            _ => {}
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}
```

The app should reject it: 1 of 5 tests fails: “Build returns an error for an unknown name”.

Why it is wrong: The user wouldn't notice that a filter is missing.

#### Wrong: Replace a comma with a space

```rs
pub trait Filter {
    fn apply(&self, text: &str) -> String;
}

pub struct Trim;

impl Filter for Trim {
    fn apply(&self, text: &str) -> String {
        text.trim().to_string()
    }
}

pub struct Lowercase;

impl Filter for Lowercase {
    fn apply(&self, text: &str) -> String {
        text.to_lowercase()
    }
}

pub struct Replace {
    pub from: String,
    pub to: String,
}

impl Filter for Replace {
    fn apply(&self, text: &str) -> String {
        text.replace(&self.from, &self.to)
    }
}

pub fn build(names: &[&str]) -> Result<Vec<Box<dyn Filter>>, String> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for name in names {
        match *name {
            "trim" => filters.push(Box::new(Trim)),
            "lowercase" => filters.push(Box::new(Lowercase)),
            "no-commas" => filters.push(Box::new(Replace {
                from: String::from(","),
                to: String::from(" "),
            })),
            other => return Err(format!("unknown filter: {other}")),
        }
    }
    Ok(filters)
}

pub fn run(filters: &[Box<dyn Filter>], text: &str) -> String {
    let mut result = text.to_string();
    for filter in filters {
        result = filter.apply(&result);
    }
    result
}
```

The app should reject it: 1 of 5 tests fails: “Build knows three names”.

Why it is wrong: `no-commas` removes them, so `to` is an empty string.

### 19. Generics or trait objects?

*Lesson*

**Connect each task to the design that fits best.**

- Return the smaller of two values of the same type goes to: `fn smaller<T: PartialOrd>(a: T, b: T) -> T`
- Remember one value and when it was stored, for a type that the user of your library chooses goes to: `struct Saved<T> { value: T, minute: u32 }`
- Keep all the windows of a program in one list. Other crates can add new kinds of windows goes to: `Vec<Box<dyn Window>>`
- A payment is in cash or by card. There are no other ways, and each one needs different data goes to: `enum Payment { Cash(u32), Card(String) }`

Why: The first two work with one type at a time, and the compiler knows it: generics. The windows are mixed, and nobody knows all the types: trait objects. For payments, all cases are known: an enum.

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 20. Box<dyn Error>

*Lesson*

**For which functions does `Box<dyn Error>` fit better than an enum?**

- Correct: `run` in a small tool. It reads a file and calculates something, and `main` prints any error and ends the program. *Nobody needs to tell the errors apart.*
- Correct: `main` in an experiment, in which you try three functions that return different errors. *`?` works for all of them, without any `From`.*
- Wrong: `reserve` in a library. If the seat is taken, the caller offers another one, and if the name is missing, they ask for it. *The caller reacts in two different ways, so the type should name the cases.*
- Wrong: A function that can only fail with a `ParseIntError`. *There is only one type of error, so return that one. It says more to the caller.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 21. Add up the numbers in a file

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: One box for three errors

```rs
use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}
```

The app should accept it: all 6 tests pass.

#### Wrong: Return a text as the error

```rs
use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
    }
    if sum > 1000 {
        return Err(format!("{sum} kg is more than 1000 kg").into());
    }
    Ok(sum)
}
```

The app should reject it: 1 of 6 tests fails: “Total weight returns too heavy above 1000”.

Why it is wrong: `Box<dyn Error>` can contain a `String` too, but then the caller only gets a sentence. The task asks for a `TooHeavy`.

#### Wrong: Stop at the first line above the limit

```rs
use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        sum += line.trim().parse::<u32>()?;
        if sum > 1000 {
            return Err(Box::new(TooHeavy(sum)));
        }
    }
    Ok(sum)
}
```

The app should reject it: 1 of 6 tests fails: “Total weight returns too heavy above 1000”.

Why it is wrong: The error should contain the sum of all lines, so compare it after the loop.

#### Wrong: Leave out lines that aren't numbers

```rs
use std::error::Error;
use std::fmt;
use std::fs;

#[derive(Debug)]
pub struct TooHeavy(pub u32);

impl fmt::Display for TooHeavy {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} kg is more than 1000 kg", self.0)
    }
}

impl Error for TooHeavy {}

pub fn total_weight(path: &str) -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(path)?;
    let mut sum = 0;
    for line in text.lines() {
        if let Ok(kilos) = line.trim().parse::<u32>() {
            sum += kilos;
        }
    }
    if sum > 1000 {
        return Err(Box::new(TooHeavy(sum)));
    }
    Ok(sum)
}
```

The app should reject it: 1 of 6 tests fails: “Total weight returns the error of parse”.

Why it is wrong: The sum would be too low, and nobody would notice.

### 22. Associated types

*Lesson*

**For which traits does an associated type fit better than a type parameter?**

- Correct: A trait for collections, with a method that returns the first element. *A given collection always has the same type of elements.*
- Correct: A trait for file formats, with a method that reads a file. A picture format gives a `Picture`, a text format a `String`. *Each format has exactly one type that comes out.*
- Wrong: A trait for converting a value to another type. A length can become metres, feet or miles. *One type should implement it several times, so the target has to be a type parameter.*
- Wrong: A trait whose method `describe` returns a `String` for every type. *The result has the same type everywhere. Write `String` in the signature.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 23. Machines with different products

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Each machine chooses its product

```rs
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Return the number after the change

```rs
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        Some(self.left)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}
```

The app should reject it: 3 of 5 tests fail: “All products collects everything”, “All products takes what is left”, “Countdown goes down to 1”.

Why it is wrong: The countdown would start one too low and end with 0.

#### Wrong: Stop before the last ticket

```rs
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next >= self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}
```

The app should reject it: 2 of 5 tests fail: “All products collects everything”, “Tickets go up to the last one”.

Why it is wrong: The task says up to and including `last`.

#### Wrong: Return only one product

```rs
pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next > self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    if let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}
```

The app should reject it: 3 of 5 tests fail: “All products collects everything”, “All products takes what is left”, “All products works for any machine”.

Why it is wrong: `if let` runs at most once. `while let` goes on until there is a `None`.

### 24. Quiz: traits and generics

*Quiz*

The pass mark is 8 of 10. Get more than 2 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **This program doesn't compile. Why?**
   
   ```rust
   trait Animal {
       fn name(&self) -> String;
       fn legs(&self) -> u32 {
           4
       }
   }
   
   struct Hen;
   
   impl Animal for Hen {
       fn legs(&self) -> u32 {
           2
       }
   }
   ```
   
   - Correct: `name` is missing in the `impl`. *`name` has no body in the trait, so each type has to write it.*
   - Wrong: A type can't replace `legs`, because it has a body in the trait. *That is exactly what a default method allows.*
   - Wrong: `Hen` has no fields. *A struct without fields can have traits like any other.*
   - Wrong: `Hen` needs a `derive` for `Animal`. *`derive` only works for certain traits, such as `Debug`. For your own trait, you write an `impl`.*

2. **Which bounds does this function need?**
   
   ```rust
   fn report<T>(old: T, new: T) {
       if old != new {
           println!("now {new}");
       }
   }
   ```
   
   - Correct: `PartialEq` and `Display`. *`!=` needs `PartialEq`, and `{}` needs `Display`.*
   - Wrong: `PartialOrd` and `Debug`. *The function asks whether the values differ, and not which one is larger. `Debug` is for `{:?}`.*
   - Wrong: `Clone` and `Display`. *Nothing is copied here, but `!=` needs a trait too.*
   - Wrong: None, because `T` stands for any type. *For that reason, the function can only do what every type can do. Not every type can be compared or printed.*

3. **`Cat` and `Dog` both have the trait `Animal`. Which signature allows the call `meet(&cat, &dog)`?**
   
   - Correct: `fn meet(a: &impl Animal, b: &impl Animal)`. *Each `impl Animal` can be another type.*
   - Correct: `fn meet(a: &dyn Animal, b: &dyn Animal)`. *A `&dyn Animal` can point to any type with the trait.*
   - Wrong: `fn meet<T: Animal>(a: &T, b: &T)`. *Both arguments need the same type here, because there is only one `T`.*
   - Wrong: `fn meet<T>(a: &T, b: &T)`. *`T` is still only one type. And without a bound, the function couldn't call any method of `Animal`.*

4. **What does this print?**
   
   ```rust
   #[derive(PartialEq, Eq, PartialOrd, Ord)]
   struct Version {
       major: u32,
       minor: u32,
   }
   
   fn main() {
       let a = Version { major: 2, minor: 0 };
       let b = Version { major: 1, minor: 9 };
       println!("{}", a < b);
   }
   ```
   
   - Correct: `false`. *The first field decides, and 2 isn't less than 1. `minor` would only count if `major` were equal.*
   - Wrong: `true`. *That would be right if `minor` were compared first.*
   - Wrong: Nothing, because a struct can't be compared with `<`. *It can, with the derived `PartialOrd`.*

5. **You want to print a `HashMap<String, u32>` with `{}`, in a format of your own. What works?**
   
   - Correct: A tuple struct around the `HashMap`, with an `impl Display`. *Then the type is yours.*
   - Wrong: A trait of your own with a method that returns the text, and an `impl` for `HashMap<String, u32>`. *You are allowed to do that, but `{}` needs the trait `Display`.*
   - Wrong: `impl Display for HashMap<String, u32>`. *Neither the trait nor the type is yours.*
   - Wrong: `#[derive(Display)]` on the variable. *`derive` belongs above a type definition, and it doesn't work for `Display`.*

6. **Connect each type to what a variable of this type contains on the stack.**
   
   - `&Car` goes to: One pointer to a value that belongs to somebody else
   - `Box<Car>` goes to: One pointer to a value on the heap that it owns
   - `&dyn Weight` goes to: One pointer to a value, and one to a vtable
   - `Car` goes to: The fields themselves
   
   Why: `dyn` adds the second pointer, because the type is only known at run time. A `Box` frees its value at the end of its scope, and a reference doesn't.

7. **For which of these do you need a trait object?**
   
   - Correct: A list with buttons, pictures and texts, and other crates may add more types. *The types are mixed, and you don't know all of them.*
   - Wrong: A function that prints the larger of two values. *Generics are enough. The type is known in every call.*
   - Wrong: A struct that stores two values of the same type. *That is a generic struct, with one type parameter.*
   - Wrong: A value that is either a number or a text, and nothing else. *If you know all the cases, an enum fits better.*

8. **A trait has `type Output;` and the method `fn run(&self) -> Self::Output;`. Who chooses the type?**
   
   - Correct: The `impl` for each type. *It contains a line such as `type Output = u32;`.*
   - Wrong: The caller of `run`. *The caller can't choose. It depends on the type that `run` is called on.*
   - Wrong: The trait. *The trait only says that there has to be a type.*

9. **From “Errors”: In a function that returns `Result<u32, SizeError>`, `text.parse::<u32>()?` doesn't compile. The message says that `?` couldn't convert the error. Which changes repair it?**
   
   - Correct: Write `impl From<ParseIntError> for SizeError`. *`?` uses `From` to convert the error.*
   - Correct: Change the return type to `Result<u32, Box<dyn Error>>`. *A `ParseIntError` has the trait `Error`, so `?` can put it into the box. The other errors in the function need the trait too.*
   - Wrong: Write `impl From<SizeError> for ParseIntError`. *That is the wrong direction. The `ParseIntError` is there, and the `SizeError` is needed.*
   - Wrong: Derive `Debug` for `SizeError`. *That makes it possible to print the error, and not to convert to it.*

10. **From “Crates and tests”: The function `clean` in `src/lib.rs` has no `pub`. Which tests can call it?**
   
   - Correct: A test in a `mod tests` in `src/lib.rs`. *Code in a module can use the private functions of the module around it.*
   - Wrong: A test in the file `tests/clean.rs`. *That file is a crate of its own and sees only what is public.*
   - Wrong: No test, because it is private. *Private only means that code outside of the module can't use it.*
