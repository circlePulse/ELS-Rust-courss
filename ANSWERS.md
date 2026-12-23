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

### 8. Write one yourself

*Exercise*

If you change nothing: “Expected: it ran. What happened: it did not compile (E0601)”.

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

#### Correct: Give the result a name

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

#### Correct: Empty brackets everywhere

```rs
fn main() {
    let boat = "Meeuw";
    let crates = 8;
    let weight = 25;
    println!("The {} carries {} crates.", boat, crates);
    println!("Each crate weighs {} kilos.", weight);
    println!("Together that is {} kilos.", crates * weight);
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

The app should reject it: “Expected: it ran. What happened: it did not compile (E0423)”.

Why it is wrong: Rust looks for a function called `println` and does not find one. `println!` is a macro.

#### Wrong: Leaving out main

```rs
let boat = "Meeuw";
let crates = 8;
let weight = 25;
println!("The {boat} carries {crates} crates.");
println!("Each crate weighs {weight} kilos.");
println!("Together that is {} kilos.", crates * weight);
```

The app should reject it: “Expected: it ran. What happened: it did not compile (“expected item, found keyword `let`”)”.

Why it is wrong: The lines are all right, but they stand outside of every function. A program needs a `main` where it can begin.

#### Wrong: A calculation between the brackets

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

The app should reject it: “Expected: it ran. What happened: it did not compile (“invalid format string: expected `}`, found `*`”)”.

Why it is wrong: Only a name can stand there. For anything longer, leave the brackets empty and put it after the text.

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

Why it is wrong: `print!` does not start a new line afterwards, so all three sentences end up on one line.

### 9. Errors and their causes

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

If you change nothing: the code compiles, but the tests cannot use it (E0432).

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should accept it: all 11 tests pass.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    if a >= b && a >= c {
        a
    } else {
        larger(b, c)
    }
}
```

The app should accept it: all 11 tests pass.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    a.max(b).max(c)
}
```

The app should accept it: all 11 tests pass.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: 2 of 11 tests fail: “No leap year is missing”, “Whole centuries are an exception”.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: 2 of 11 tests fail: “No leap year is missing”, “Whole centuries are an exception”.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: 1 of 11 tests fails: “Shipping has a fixed price up to 10 kilos”.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: 1 of 11 tests fails: “Shipping adds 1 for every kilo above 10”.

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: 5 of 11 tests fail: “Larger finds the larger number”, “Larger works for every i32”, “Largest finds the largest of three”, “Largest works for equal numbers”, “Largest works for every i32”.

Why it is wrong: This gives back the smaller number.

#### Wrong: Leaving out the third number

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

pub fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(a, b)
}
```

The app should reject it: 2 of 11 tests fail: “Largest finds the largest of three”, “Largest works for every i32”.

Why it is wrong: This is right as long as `c` is not the largest. `largest(4, 7, 9)` has to be 9.

#### Wrong: Forgetting that numbers can be equal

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

The app should reject it: 2 of 11 tests fail: “Largest works for equal numbers”, “Largest works for every i32”.

Why it is wrong: For `largest(9, 9, 4)`, neither of the first two is larger than the other, so the last case gives back the 4.

#### Wrong: A function without pub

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

fn largest(a: i32, b: i32, c: i32) -> i32 {
    larger(larger(a, b), c)
}
```

The app should reject it: the code compiles, but the tests cannot use it (E0603).

Why it is wrong: Without `pub`, only the code in the same file can use the function. The tests are in another file.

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

If you change nothing: the code compiles, but the tests cannot use it (E0432).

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

The app should accept it: all 18 tests pass.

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

The app should accept it: all 18 tests pass.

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

The app should accept it: all 18 tests pass.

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

fn divisor_from(n: u32, d: u32) -> u32 {
    if n % d == 0 { d } else { divisor_from(n, d - 1) }
}

pub fn largest_divisor(n: u32) -> u32 {
    divisor_from(n, n - 1)
}

fn departure_from(time: u32, a: u32, b: u32) -> u32 {
    if time % b == 0 { time } else { departure_from(time + a, a, b) }
}

pub fn meet_again(a: u32, b: u32) -> u32 {
    departure_from(a, a, b)
}
```

The app should accept it: all 18 tests pass.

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

The app should reject it: 4 of 18 tests fail: “Digit sum adds every digit”, “Digit sum copes with zeros”, “Digit sum works for every small number”, “Digit sum works for the largest number”.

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

The app should reject it: 2 of 18 tests fail: “Digit sum copes with zeros”, “Digit sum works for every small number”.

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

The app should reject it: 7 of 18 tests fail: “Every call starts afresh”, “Steps to one can take long”, “Steps to one copes with large numbers on the way”, “Steps to one follows the example”, “Steps to one needs no step for 1”, “Steps to one works for every number up to 10 000”, “Steps to one works for other numbers”.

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

The app should reject it: 6 of 18 tests fail: “Every call starts afresh”, “Steps to one can take long”, “Steps to one copes with large numbers on the way”, “Steps to one follows the example”, “Steps to one works for every number up to 10 000”, “Steps to one works for other numbers”.

Why it is wrong: If the first `if` halves the number, the second one looks at the new number and may change it again in the same round. The two cases need an `else`.

#### Wrong: Going one number too far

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

The app should reject it: 4 of 18 tests fail: “Largest divisor can be 1”, “Largest divisor finds the largest”, “Largest divisor is smaller than the number”, “Largest divisor works for every number up to 1000”.

Why it is wrong: `1..=n` ends with `n` itself. Every number can be divided by itself, so the function always gives back `n`.

#### Wrong: Going up instead of down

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

The app should reject it: 2 of 18 tests fail: “Largest divisor finds the largest”, “Largest divisor works for every number up to 1000”.

Why it is wrong: Counting up from 1, the first number that fits is 1.

#### Wrong: Multiplying the two numbers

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

The app should reject it: 3 of 18 tests fail: “Meet again can be the first departure”, “Meet again finds the first time”, “Meet again works for long waits”.

Why it is wrong: After 4 times 6 minutes, both ferries leave together. But that is not the first time: they also do after 12 minutes.

#### Wrong: Beginning at 0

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

The app should reject it: 3 of 18 tests fail: “Meet again can be the first departure”, “Meet again finds the first time”, “Meet again works for long waits”.

Why it is wrong: 0 can be divided by everything, so the search is over before it begins. The task asks for the next time.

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

### 14. Five trips

*Exercise*

If you change nothing: “Expected: it ran. What happened: it did not compile (E0601)”.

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

#### Correct: Do everything in one loop

```rs
const SEATS: i32 = 50;

fn main() {
    let passengers = [31, 18, 44, 27, 12];
    let mut empty = [0; 5];
    let mut trips = (0, 0);
    let mut average = 0;
    for i in 0..passengers.len() {
        empty[i] = SEATS - passengers[i];
        average += passengers[i];
        if passengers[i] >= 30 {
            trips.0 += 1;
        } else {
            trips.1 += 1;
        }
    }
    let average: f64 = average as f64 / passengers.len() as f64;
    println!("Passengers: {passengers:?}");
    println!("Empty seats: {empty:?}");
    println!("{} busy trips, {} quiet trips", trips.0, trips.1);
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

The app should reject it: “Expected: it ran. What happened: it did not compile (E0594)”.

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

The app should reject it: “Expected: it ran. What happened: it crashed”.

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

The app should reject it: “Expected: it ran. What happened: it did not compile (E0277)”.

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

The app should reject it: “Expected: it ran. What happened: it did not compile (“missing type for `const` item”)”.

Why it is wrong: For a constant, you always have to write down the type.

### 15. Syntax check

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

7. **From “Toolchain and Cargo”: you are working on a program and want to see whether it still compiles, as quickly as possible. What do you type?**
   
   - Correct: `cargo check`. *It checks nearly everything, but does not produce a program.*
   - Wrong: `cargo run`. *This also produces the program and starts it.*
   - Wrong: `cargo build --release`. *This is the slowest, because the program is also made fast.*

8. **From “Toolchain and Cargo”: what do you know from this part of a message?**
   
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

If you change nothing: the code compiles, but the tests cannot use it (E0432).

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should accept it: all 13 tests pass.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should accept it: all 13 tests pass.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; 3];
    for i in 0..decks.len() {
        counts[decks[i]] += 1;
    }
    counts
}
```

The app should accept it: all 13 tests pass.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 2 of 13 tests fail: “Multiples are in order”, “Multiples can be many”.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 2 of 13 tests fail: “Multiples are in order”, “Multiples can be many”.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 4 of 13 tests fail: “Running total adds as it goes”, “Running total can go down”, “Running total works for a long list”, “Running total works for a mixed list”.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 5 of 13 tests fail: “Running total adds as it goes”, “Running total can go down”, “Running total of nothing is nothing”, “Running total works for a long list”, “Running total works for a mixed list”.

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 1 of 13 tests fails: “Running total of nothing is nothing”.

Why it is wrong: That works until somebody gives you an empty list. Then position 0 is not there, and the program panics.

#### Wrong: A list that is as long as the crates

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0; decks.len()];
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 4 of 13 tests fail: “Crates per deck counts each deck”, “Crates per deck of nothing is three zeros”, “Crates per deck works for every size”, “Every deck has a place”.

Why it is wrong: There are always three decks. With one crate, this list has only one position, and with four crates it has one too many.

#### Wrong: Counting into an empty list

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts: Vec<i32> = Vec::new();
    for deck in decks {
        counts[deck] += 1;
    }
    counts
}
```

The app should reject it: 5 of 13 tests fail: “Crates per deck counts each deck”, “Crates per deck of nothing is three zeros”, “Crates per deck starts afresh each time”, “Crates per deck works for every size”, “Every deck has a place”.

Why it is wrong: An empty list has no position 0. You can only change a value that is already there, so begin with three zeros.

#### Wrong: Setting instead of adding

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

pub fn crates_per_deck(decks: Vec<usize>) -> Vec<i32> {
    let mut counts = vec![0, 0, 0];
    for deck in decks {
        counts[deck] = 1;
    }
    counts
}
```

The app should reject it: 4 of 13 tests fail: “Crates per deck counts each deck”, “Crates per deck starts afresh each time”, “Crates per deck works for every size”, “Every deck has a place”.

Why it is wrong: `= 1` only remembers that there is a crate. The second crate on the same deck is not counted.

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

7. **From “Rust syntax, fast”: what does this print?**
   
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

8. **From “Rust syntax, fast”: why does this function not compile?**
   
   ```rust
   fn shout(text: String) -> String {
       format!("{text}!");
   }
   ```
   
   - Correct: The semicolon throws the result away. *Without the semicolon, the new text is the value of the function.*
   - Wrong: `text` is not marked `mut`. *The function does not change `text`. It only reads it.*
   - Wrong: `format!` prints and gives nothing back. *`println!` prints. `format!` gives back a `String`.*

## Ownership

### 1. Every value has one owner

*Lesson*

**After `let b = a;`, who frees the text?**

- Correct: `b`, when it goes out of scope. *`b` is the owner now, so its scope decides.*
- Wrong: `a`, because it created the text. *Who created it does not matter. Ownership moved to `b`.*
- Wrong: Both, one after the other. *That would free the same memory twice, which is exactly what the rule prevents.*
- Wrong: Nobody, so it is never freed. *The rule always holds: the text is freed when its owner goes out of scope.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. Follow a String through memory

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
hi there, 3
```

### 3. Can you still use it?

*Predict*

**What happens when you try to run this?**

- Correct: It does not compile. *`greet(user)` moves the text into `greet`. After that line `user` owns nothing, so the compiler refuses the last line.*
- Wrong: It prints both lines. *It would in a language where both names refer to the same object. Here, `user` gave its value away.*
- Wrong: It prints the first line, then crashes. *Rust finds this mistake while compiling, so the program never starts.*
- Wrong: It prints both lines, but the second name is empty. *A moved variable is not an empty text. The compiler does not let you read it.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the compiler's error, E0382.

### 4. When you do get a copy

*Lesson*

**After which of these can you still use `x`?**

- Correct: `let x = 7; let y = x;`. *A whole number is `Copy`, so `x` keeps its value.*
- Correct: `let x = true; let y = x;`. *`bool` is `Copy` too.*
- Correct: `let x = String::from("a"); let y = x.clone();`. *`y` gets its own text, and `x` keeps the original.*
- Wrong: `let x = String::from("a"); let y = x;`. *A `String` moves. `y` is the owner now.*

**`depths` is a `Vec<i32>`. After which of these can you still use `depths`?**

- Correct: `for i in 0..depths.len()`, with `depths[i]` inside. *This goes through the positions, and the list is only read.*
- Correct: `for depth in depths.clone()`. *The loop uses up the copy. It costs a second list, and Borrowing, a later module, shows a way without one.*
- Wrong: `for depth in depths`. *The list moves into the loop.*
- Wrong: `let list = depths;` and then `for depth in list`. *The loop is not the problem here. The list has already moved from `depths` to `list`.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. Copy or move?

*Predict*

**What happens when you try to run this?**

- Correct: It prints `Total: 20 becomes 40`. *`price` is a number, so `double` gets a copy. `label` does move, but nobody uses it afterwards.*
- Wrong: It does not compile, because `price` was given to `double`. *Numbers are `Copy`. `double` gets its own copy, and `price` stays usable.*
- Wrong: It does not compile, because `label` was given to `title`. *It was, but moving is not a mistake. Only *using* `label` after the move would be, and nothing does.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
Total: 20 becomes 40
```

### 6. Fix a use after a move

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

The app should accept it: all 7 tests pass.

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

The app should accept it: all 7 tests pass.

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

The app should accept it: all 7 tests pass.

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

The app should accept it: all 7 tests pass.

#### Wrong: The answer for Ada, written out by hand

```rs
pub fn receipt(_customer: String) -> String {
    String::from("*** Ada ***\nPaid by Ada")
}
```

The app should reject it: 6 of 7 tests fail: “Every receipt stands alone”, “Keeps every name as it is”, “Keeps every sign in a name”, “Works for another name”, “Works for long names”, “Works for short names”.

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

The app should reject it: 7 of 7 tests fail: “Every receipt stands alone”, “Keeps every name as it is”, “Keeps every sign in a name”, “Works for another name”, “Works for long names”, “Works for short names”, “Works for the example”.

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
- Wrong: Nothing, because only the part on the stack is copied. *That describes a move. A clone copies the text itself.*
- Wrong: The original name, which can no longer be used. *The original stays exactly as it was. That is the point of a clone.*

### 7. Into a function and back

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
ahoy!
```

### 8. Take it, change it, give it back

*Exercise*

If you change nothing: 10 of 10 tests fail: “Adds the name on a new line”, “Always adds a new line”, “Every letter stands alone”, “Hands back the same letter”, “Hands back the same letter for long texts”, “Keeps the name as it is”, “Keeps the rest of the letter”, “Works for long letters”, “Works for long names”, “Works for short texts”.

#### Correct: Move it into a mut variable

```rs
pub fn sign(letter: String, name: String) -> String {
    let mut signed = letter;
    signed.push_str("\n");
    signed.push_str(&name);
    signed
}
```

The app should accept it: all 10 tests pass.

#### Correct: Mark the parameter as mut

```rs
pub fn sign(mut letter: String, name: String) -> String {
    letter.push('\n');
    letter.push_str(&name);
    letter
}
```

The app should accept it: all 10 tests pass.

#### Correct: Use +

```rs
pub fn sign(letter: String, name: String) -> String {
    letter + "\n" + &name
}
```

The app should accept it: all 10 tests pass.

#### Wrong: Building a new text with format!

```rs
pub fn sign(letter: String, name: String) -> String {
    format!("{letter}\n{name}")
}
```

The app should reject it: 2 of 10 tests fail: “Hands back the same letter”, “Hands back the same letter for long texts”.

Why it is wrong: The words are right, but this copies the letter into a new text and throws the original away. The task asks for the same letter back.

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

Why it is wrong: It signs a copy, and the letter it was given is thrown away.

#### Wrong: Forgetting the new line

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

### 9. When the owner goes out of scope

*Lesson*

**What does `drop(x)` do when `x` is a `String`?**

- Correct: It takes ownership of `x`, which is then freed when `drop` ends. *It is an ordinary move into a function that does not give anything back.*
- Wrong: It marks `x`, so that it is freed when the program has time. *There is no later. The text is freed before the next line runs.*
- Wrong: It empties the text, but `x` stays a usable, empty `String`. *`drop` does not empty the text, it takes it away. Reading `x` afterwards is error E0382.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 10. Who is freed first?

*Predict*

**In which order are the three values freed?**

- Correct: b, then c, then a. *`b` moved into `keep`, so it is freed when `keep` ends. The variables of `main` follow at the end, the newest first.*
- Wrong: a, then b, then c. *`b` does not wait for the others, because `main` no longer owns it. And the variables of a function are freed newest first.*
- Wrong: c, then b, then a. *That would be right if `b` still belonged to `main`. But it moved into `keep`.*
- Wrong: b, then a, then c. *`b` does come first. The other two are freed in reverse order, so `c` goes before `a`.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
keeping b
freeing b
still here: a and c
freeing c
freeing a
```

### 11. Free it at the right moment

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

#### Correct: A block inside a block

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
    {
        let sail = Noisy { name: String::from("sail") };
        {
            let rope = Noisy { name: String::from("rope") };
            println!(
                "on board: {}, {}, {} and {}",
                lamp.name, flag.name, rope.name, sail.name
            );
        }
        println!("it is noon");
    }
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

Why it is wrong: The sail is still needed until noon. Here it is freed together with the rope.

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

The app should reject it: “Expected: it ran. What happened: it did not compile (E0382)”.

Why it is wrong: `drop` takes the rope, so its name cannot be printed afterwards.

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

Why it is wrong: The lines appear at the right place, but the values are still freed at the end. So `freeing rope` and `freeing sail` appear twice.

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

The app should reject it: “Expected: it ran. What happened: it did not compile (E0425)”.

Why it is wrong: `sail` only exists inside the inner block. After the block, the name is unknown.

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

Why it is wrong: Without your help, the newest variable goes first, so the flag is freed before the lamp. Here they are freed by hand, in the wrong order.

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

Why it is wrong: Printing only reads `holder`, so it is still the owner afterwards. The program still compiles.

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

Why it is wrong: E0382 is there, but the task asks for no other error. Calling `push` on a variable without `mut` adds E0596.

### 13. Check what you know about ownership

*Quiz*

The pass mark is 5 of 6. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **`a` is a `String`. What does `let b = a;` copy?**
   
   - Correct: Only the pointer, the length and the capacity. *The three small values on the stack go to `b`. The text on the heap is not touched.*
   - Wrong: The text on the heap. *That is what `clone` does.*
   - Wrong: Everything, on the stack and on the heap. *A move never copies the heap data, however large it is.*

2. **`a` is a `String`. Each of these lines stands on its own. Connect it to what it does.**
   
   - `let b = a;` goes to: Makes `b` the owner of the same text
   - `let b = a.clone();` goes to: Makes a second text
   - `drop(a);` goes to: Frees the text now
   - `println!("{a}");` goes to: Only reads the text
   
   Why: Only `let b = a;` and `drop(a);` take `a` away from you. After the other two, `a` is still the owner.

3. **`main` calls `show(text)`, and `text` is a `String`. When is it freed?**
   
   ```rust
   fn show(text: String) {
       println!("{text}");
   }
   ```
   
   - Correct: When `show` ends. *The parameter became the owner, and it goes out of scope there.*
   - Wrong: When `main` ends. *`main` gave the text away, so its scope no longer matters.*
   - Wrong: Only if `show` calls `drop`. *That is not needed. Every owner frees its value when it goes out of scope.*

4. **Which of these types are copied by `let y = x;`, so that `x` stays usable?**
   
   - Correct: `i32`, a whole number. *Numbers are `Copy`.*
   - Correct: `bool`, true or false. *`bool` is `Copy`.*
   - Wrong: `String`, a text that can grow. *It owns heap memory, so it moves.*
   - Wrong: `Vec<i32>`, a list of whole numbers that can grow. *The list keeps its items on the heap, so it moves, even though each number in it is `Copy`.*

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
   
   - Correct: The place where `token` was given away. *The compiler marks it with the word “moved”, as in “value moved here”. That line, or the one that uses `token` afterwards, has to change.*
   - Wrong: A place where `token` was never given a value. *That is a different error, about a variable that may not have been set.*
   - Wrong: A missing `mut`. *`mut` is about changing a value, not about who owns it.*

### 14. Run a cloakroom

*Project*

Press **Start project** first. If you change nothing and check milestone 1: 10 of 10 tests fail: “A new coat goes to the end”, “An empty room gets its first coat”, “Every room stands alone”, “It is the coat itself and not a copy”, “The other coats are still the same ones”, “Two equal coats are both kept”, “Works for a full room and any coat”, “Works for huge rooms”, “Works for short and long texts”, “Works for small rooms”.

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

Check milestone 3 and the app should accept it: all 30 tests pass.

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

Check milestone 1 and the app should reject it: 1 of 10 tests fails: “It is the coat itself and not a copy”.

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

Check milestone 1 and the app should reject it: 6 of 10 tests fail: “A new coat goes to the end”, “It is the coat itself and not a copy”, “The other coats are still the same ones”, “Works for a full room and any coat”, “Works for huge rooms”, “Works for small rooms”.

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

Check milestone 2 and the app should reject it: 1 of 18 tests fails: “The room keeps the original coats”.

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

Check milestone 2 and the app should reject it: 6 of 18 tests fail: “Both lists name every coat”, “Every list stands alone”, “Works for a full room with equal coats”, “Works for huge rooms”, “Works for short and long texts”, “Works for small rooms”.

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

Check milestone 3 and the app should reject it: 11 of 30 tests fail: “Every room stands alone”, “It is the coat itself and not a copy”, “The coat is no longer in the room”, “The last coat leaves an empty room”, “The other coats are still the same ones”, “The others keep their order”, “Works for a full room with equal coats”, “Works for a huge room”, “Works for every number in a larger room”, “Works for every number in a small room”, “Works for short and long texts”.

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

### 1. Lend it instead

*Lesson*

**`word` is a `String`. After which of these lines can you still use `word`?**

- Correct: `let n = measure(&word);`, where `measure` takes a `&String`. *The text was only lent. The loan is over when the call ends.*
- Correct: `let r = &word;`. *`r` is a reference. `word` stays the owner, and both can be read.*
- Wrong: `let other = word;`. *This is a move. `other` is the owner now.*
- Wrong: `keep(word);`, where `keep` takes a `String`. *Without the `&`, the text moves into the function.*

**`main` calls `measure(&word)`. What happens to the text when `measure` ends?**

- Correct: Nothing. `word` still owns it. *The reference is gone, but it was never the owner. The text is freed when `word` goes out of scope.*
- Wrong: It is freed, because `text` goes out of scope. *`text` does go out of scope, but it is only a reference. Only an owner frees its value.*
- Wrong: It moves back into `word`. *It never left. Nothing has to move back.*
- Wrong: A copy of it is freed. *No copy was made. The function read the original.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 2. A loan, step by step

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 7 of 7, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
hey: 3 bytes
```

### 3. Read without taking

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Go through the borrowed list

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

The app should accept it: all 22 tests pass.

#### Correct: Go through the positions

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

The app should accept it: all 22 tests pass.

#### Correct: Let the list do the work

```rs
pub fn same_length(a: &String, b: &String) -> bool {
    a.len() == b.len()
}

pub fn total_length(words: &Vec<String>) -> usize {
    words.iter().map(|word| word.len()).sum()
}

pub fn count_longer(words: &Vec<String>, limit: usize) -> usize {
    words.iter().filter(|word| word.len() > limit).count()
}

pub fn longest(words: &Vec<String>) -> String {
    words.iter().rev().max_by_key(|word| word.len()).unwrap().clone()
}

pub fn report(words: Vec<String>) -> String {
    format!("{} (longest: {})", words.join(" "), longest(&words))
}
```

The app should accept it: all 22 tests pass.

#### Wrong: Comparing the texts themselves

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

The app should reject it: 5 of 22 tests fail: “Lengths are counted in bytes”, “Same length compares two lengths”, “Same length works for every length”, “Spaces and other signs count too”, “Spare room does not count”.

Why it is wrong: `a == b` asks whether both say the same. `boat` and `tide` do not, but they have the same length.

#### Wrong: Taking the list out of the reference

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

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `*words` is the list itself, and the loop would use it up. But the list was only lent to you, so you cannot give it away.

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

The app should reject it: it does not compile, with error E0277.

Why it is wrong: `words` already is a reference. Another `&` in front makes a reference to that, and a loop cannot go through it.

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

The app should reject it: 7 of 22 tests fail: “Asking again gives the same answer”, “Count longer leaves out the limit itself”, “Count longer of nothing is 0”, “Count longer works for every limit”, “Lengths are counted in bytes”, “Spaces and other signs count too”, “Spare room does not count”.

Why it is wrong: With `>=`, a text that has exactly `limit` bytes is counted too.

#### Wrong: Counting letters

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

The app should reject it: 1 of 22 tests fails: “Lengths are counted in bytes”.

Why it is wrong: `é` is one letter and two bytes. The task asks for what `len()` gives.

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

The app should reject it: 6 of 22 tests fail: “Asking again gives the same answer”, “Lengths are counted in bytes”, “Spaces and other signs count too”, “Spare room does not count”, “Total length adds up all words”, “Total length works for every size”.

Why it is wrong: `=` replaces the sum. To add to it, write `+=`.

#### Wrong: Taking the last of the longest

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

The app should reject it: 3 of 22 tests fail: “Longest gives the first of several”, “Report leaves the texts as they are”, “Report names all texts and the longest”.

Why it is wrong: With `>=`, a text of the same length replaces the one that was found before. The task asks for the first.

#### Wrong: Using up the list before lending it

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

Why it is wrong: `for word in words` takes the list apart, because here `words` is the list itself. Afterwards there is nothing left to lend. `for word in &words` only reads it.

#### Wrong: Giving the list away in the call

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

Why it is wrong: `longest` wants a reference. `longest(words)` hands over the list itself.

#### Wrong: Giving back what was only lent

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

Why it is wrong: `found` is a reference to a text in the caller's list. The function promises a text of its own, so it needs a clone.

### 4. Lend it to be changed

*Lesson*

**`text` is a `String` of yours. Connect each function to what a call with `text` can do. Use every answer once.**

- `fn a(text: String)` goes to: Takes the text away from you
- `fn b(text: &String)` goes to: Reads the text, and you keep it as it is
- `fn c(text: &mut String)` goes to: May change the text, and you keep it

Why: The type of the parameter tells you what the function may do. You do not have to read the rest of it.

**`fn reset(count: &mut i32)` should set the caller's number to 0. What belongs inside?**

- Correct: `*count = 0;`. *The star follows the reference, so the 0 ends up in the caller's variable.*
- Wrong: `count = 0;`. *`count` is a reference, and 0 is a number. The types do not match, so this does not compile.*
- Wrong: `let count = 0;`. *This makes a new variable with the same name. It compiles, and the caller's number stays as it was.*
- Wrong: `&mut count = 0;`. *`&mut` creates a reference. To follow one, you need the star.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 5. Change it in place

*Exercise*

If you change nothing: the code compiles, but the tests cannot use it (E0432).

#### Correct: Follow each reference

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should accept it: all 13 tests pass.

#### Correct: Go through the positions

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    let amount = *from;
    *from = 0;
    *to += amount;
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

The app should accept it: all 13 tests pass.

#### Correct: Use what is there already

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    std::mem::swap(a, b);
}

pub fn raise_all(depths: &mut Vec<i32>, by: i32) {
    for depth in depths {
        *depth += by;
    }
}

pub fn limit_all(depths: &mut Vec<i32>, highest: i32) {
    for depth in depths {
        *depth = highest.min(*depth);
    }
}

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += std::mem::take(from);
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

The app should accept it: all 13 tests pass.

#### Wrong: Overwriting before keeping

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    *a = *b;
    *b = *a;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should reject it: 2 of 13 tests fail: “Swap exchanges two numbers”, “Swap works for any two numbers”.

Why it is wrong: After `*a = *b;` both are the same, and the old value of `a` is gone.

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should reject it: 2 of 13 tests fail: “Swap exchanges two numbers”, “Swap works for any two numbers”.

Why it is wrong: `let mut first = *a;` copies the number. The copies are exchanged, and the caller's numbers stay as they were.

#### Wrong: Forgetting the star

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

Why it is wrong: `depth` is a reference, and you cannot add a number to that. `*depth` is the number.

#### Wrong: Borrowing the list only to read

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

Why it is wrong: `&*depths` lends the list for reading, so each `depth` is a shared reference, and nothing can be changed through it.

#### Wrong: Raising a clone

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should reject it: 6 of 13 tests fail: “Corrected does the steps in order”, “Corrected works for every number”, “Corrected works for every size”, “Raise all changes the list itself”, “Raise all works for every amount”, “Raise all works for every size”.

Why it is wrong: The clone has the right numbers, but it is thrown away at the end. The caller's list has not changed.

#### Wrong: Comparing the wrong way round

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should reject it: 6 of 13 tests fail: “Corrected does the steps in order”, “Corrected works for every number”, “Corrected works for every size”, “Limit all lowers what is too high”, “Limit all works for every limit”, “Limit all works for every size”.

Why it is wrong: This raises the low numbers instead of lowering the high ones.

#### Wrong: Stopping at the first one

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should reject it: 4 of 13 tests fail: “Corrected works for every size”, “Limit all lowers what is too high”, “Limit all works for every limit”, “Limit all works for every size”.

Why it is wrong: `return` leaves the whole function, so later numbers are never looked at.

#### Wrong: Emptying it before pouring

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *from = 0;
    *to += *from;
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

The app should reject it: 2 of 13 tests fail: “Pour moves everything”, “Pour works for all amounts”.

Why it is wrong: After `*from = 0;` there is nothing left to pour. Add first, or keep the number in a variable.

#### Wrong: Lending the list only to read

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

Why it is wrong: `&depths` gives you references that you can read through. To change the numbers, the loop needs `&mut depths`.

#### Wrong: Handing over the list itself

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

Why it is wrong: `raise_all` wants to borrow the list. In the call, you have to write `&mut` as well.

#### Wrong: Limiting before raising

```rs
pub fn swap(a: &mut i32, b: &mut i32) {
    let old = *a;
    *a = *b;
    *b = old;
}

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

pub fn pour(from: &mut i32, to: &mut i32) {
    *to += *from;
    *from = 0;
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

The app should reject it: 3 of 13 tests fail: “Corrected does the steps in order”, “Corrected works for every number”, “Corrected works for every size”.

Why it is wrong: 60 is doubled, limited to 100, and then raised to 103. The limit has to come last.

### 6. Many readers or one writer

*Lesson*

**A list has room for 10 numbers and holds 2. `first` is a reference to the first number and is still needed. Does the compiler allow `push`?**

- Correct: No, because the list is still lent to a reader. *`push` has to borrow the list for changing, and `first` still borrows it for reading. The compiler goes by that, and not by how much room is left. How much there is only shows when the program runs.*
- Wrong: Yes, because nothing has to move. *That may be so while the program runs. But the compiler decides before that, and it goes by the rule.*
- Wrong: Yes, because `push` only touches the end of the list. *`push` borrows the whole list for changing, and it may have to move everything.*
- Wrong: No, because the new number could overwrite the first one. *`push` adds at the end and overwrites nothing. The compiler refuses it for another reason.*

**`list` is a `Vec<i32>`. Which of these can exist at the same moment, if all of them are still needed?**

- Correct: Three shared references to `list`. *Any number of readers is fine.*
- Correct: One mutable reference to `list`, and nothing else. *One writer on its own is fine.*
- Wrong: One mutable and one shared reference to `list`. *Never both. The writer could change what the reader is looking at.*
- Wrong: Two mutable references to `list`. *There is only ever one writer.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 7. Where a borrow ends

*Trace*

Step to the end with **Next** or **Play**. The unit is finished at step 9 of 9, not before. Then press **Back**: each step should look the same as on the way forward.

At the last step, the program output should read:

```text
4 and 7
[4, 7, 8]
```

### 8. Do these two clash?

*Predict*

**What happens when you try to run this?**

- Correct: It does not compile, because of `next`. *`next` is a reference into the list, and the last line still needs it. So the list is lent to a reader when `push` wants to change it.*
- Wrong: It does not compile, because of `count`. *`count` is a plain number. `len()` borrows the list only for a moment, and the result has no connection to the list.*
- Wrong: It prints `21 of 2`. *`count` is 2, that is right. But `next` still borrows from the list when it changes, so the program is not even made. And if it were, the list might have moved, and nobody knows what `next` would lead to.*
- Wrong: It prints `21 of 3`. *`count` was worked out before 23 was added, and a number does not change by itself. But it does not come to that.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows the compiler's error, E0502.

### 9. One line moved

*Predict*

**What happens now?**

- Correct: It prints `21 of 3`. *The change is over before anybody looks at the list. And 23 is already there when the list is counted.*
- Wrong: It prints `21 of 2`. *It does compile now. But look at when the list is counted: before or after 23 is added?*
- Wrong: It does not compile, because the list changes while `next` borrows from it. *`next` is created after the `push`. When the list changes, there is no loan yet.*
- Wrong: It does not compile, because `len()` looks at the list while `next` still borrows from it. *Both of them only read. Any number of readers may be there at once.*

A wrong guess is marked, without giving the right one away. Once the guess is right, or its answer was shown, the unit is finished and the app runs the program. It shows its output:

```text
21 of 3
```

### 10. Rejected, line by line

*Trace*

The compiler refuses this program with E0502. Press **Show the compiler's message** to see that. Step to the end with **Next** or **Play**. The unit is finished at step 5 of 5, not before. Then press **Back**: each step should look the same as on the way forward.

### 11. Repair the overlap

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

#### Correct: Look again afterwards

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    scores[0] - start
}
```

The app should accept it: all 5 tests pass.

#### Wrong: Borrowing it for changing

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &mut scores[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}
```

The app should reject it: it does not compile, with error E0499.

Why it is wrong: Now `leader` is a writer, and `push` is a second one. The loan still spans the `push`.

#### Wrong: Leaving out the push

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    *leader - start
}
```

The app should reject it: 4 of 5 tests fail: “Several players can join”, “The new player goes to the end”, “Works for every leader”, “Works for every number of players”.

Why it is wrong: It compiles, because nothing changes the list any more. But the new player is missing.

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

Why it is wrong: The clone gets the new player and is thrown away at the end. The caller's list has not changed.

#### Wrong: Giving back the new player's points

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    start
}
```

The app should reject it: 3 of 5 tests fail: “It says how far ahead the leader is”, “Several players can join”, “Works for every leader”.

Why it is wrong: The function has to say how far ahead the leader is. For a leader with 41 points these are two different numbers.

#### Wrong: Looking at the last player instead

```rs
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    scores[scores.len() - 1] - start
}
```

The app should reject it: 4 of 5 tests fail: “It says how far ahead the leader is”, “Several players can join”, “Works for every leader”, “Works for every number of players”.

Why it is wrong: After the `push`, the last number is the new player's own.

#### Question after finishing

**One way to repair this is to write `let leader = scores[0];`, without the `&`, and to take away the two stars. Why does that help?**

- Correct: `leader` is a copy, so nothing is lent any more. *An `i32` is `Copy`. The number is copied out, and after that line nothing leads into the list.*
- Wrong: `leader` now owns the first place in the list. *The list still owns all of its numbers. `leader` has a copy.*
- Wrong: Without the `&`, the loan ends one line earlier. *There is no loan left that could end. The number was copied.*
- Wrong: The compiler does not check numbers. *It does. A reference to a number follows the same rule as any other.*

### 12. No reference outlives its value

*Lesson*

**Which of these functions can hand out their result as a reference?**

- Correct: One that takes a `&Vec<String>` and picks out the first name. *The name is in the caller's list, and it is still there afterwards.*
- Correct: One that takes a `&String` and gives the same reference back. *The text belongs to somebody outside of the function.*
- Wrong: One that puts a new text together with `format!`. *The new text belongs to the function and is freed when it ends. It has to be handed over itself.*
- Wrong: One that makes a clone of a text and changes it. *The clone belongs to the function too, so it has to be handed over itself.*

**The compiler says that `x` does not live long enough. What does that mean?**

- Correct: `x` is gone, and a reference to it is still needed. *Either `x` has to live longer, or the reference has to be used earlier.*
- Wrong: `x` is never used. *That is only a warning.*
- Wrong: The program takes too long to reach `x`. *This has nothing to do with time. It is about the part of the program in which `x` exists.*
- Wrong: `x` was given away before it was used. *That is a use after a move, with the error E0382.*

A wrong answer is marked, without giving the right one away. The unit is finished once every question is answered right or its answer was shown.

### 13. Return something that lasts

*Exercise*

If you change nothing: it does not compile, with error E0515, E0515.

#### Correct: Hand over the new text, lend the old one

```rs
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> &String {
    &names[0]
}
```

The app should accept it: all 6 tests pass.

#### Correct: Hand over both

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

Why it is wrong: Without the `&` it is a `String`, but the first line still promises a `&String`. Both have to match.

#### Wrong: Changing only the type of label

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

Why it is wrong: Now the first line promises a `String`, but the last line still gives a reference.

#### Wrong: Giving back the name without the number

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

Why it is wrong: `name` came in as a reference and may go out again, so this compiles. But the number is missing.

#### Wrong: Taking the name out of the list

```rs
pub fn label(name: &String, number: i32) -> String {
    format!("{number}. {name}")
}

pub fn first(names: &Vec<String>) -> String {
    names[0]
}
```

The app should reject it: it does not compile, with error E0507.

Why it is wrong: `names[0]` would leave a hole in the list, and Rust does not allow that, not even in a list of your own. Lend the name, or make a copy.

#### Wrong: Repairing only one of them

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

**Suppose that `first` returns `&names[0]`. What can the caller *not* do while the result is still needed?**

- Correct: Add a name to the list. *The result is a loan from the list. As long as it is needed, the list can only be read.*
- Wrong: Print the list. *Printing only reads, and any number of readers is fine.*
- Wrong: Call `first` again with the same list. *That is a second reader.*
- Wrong: Read the result more than once. *A reference can be used as often as you like.*

### 14. Make two borrows clash

*Exercise*

If you change nothing: “Expected: it did not compile. What happened: it ran”.

#### Correct: Read it again at the end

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

#### Correct: Move the push up

```rs
fn main() {
    let mut depths = vec![4, 7];
    let first = &depths[0];
    depths.push(9);
    println!("The first is {first}");
    println!("All of them: {depths:?}");
}
```

The app should accept it: “Correct”.

#### Correct: Read while a writer is there

```rs
fn main() {
    let mut depths = vec![4, 7];
    let first = &mut depths[0];
    println!("All of them: {depths:?}");
    *first = 5;
}
```

The app should accept it: “Correct”.

#### Wrong: Two readers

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

The app should reject it: “Expected: it did not compile. What happened: it ran”.

Why it is wrong: `first` and `again` both only look at the list, so they can be there at the same time. The program still compiles.

#### Wrong: Two writers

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

Why it is wrong: `first` borrows for changing now, and `push` does too. That is a clash as well, but its error is E0499.

#### Wrong: Giving depths a new list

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

Why it is wrong: The owner gets a new value while the old one is lent. That is error E0506.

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

Why it is wrong: The clash is there, but E0596 comes on top of it. The task asks for no other error.

### 15. Borrowing check

*Quiz*

The pass mark is 7 of 8. Get more than 1 wrong on the first try and the unit should stay unfinished and offer another round. Later tries are possible, but do not count.

1. **`list` is a `Vec<i32>`, marked `mut`. Which of these compile?**
   
   - Correct: `let a = &list; let b = &list; println!("{a:?} {b:?}");`. *Two readers are fine.*
   - Correct: `let a = &mut list; a.push(3); println!("{list:?}");`. *`a` is not needed after the `push`, so the loan is over when `list` is printed.*
   - Wrong: `let a = &list; list.push(3); println!("{a:?}");`. *`a` is still needed below the `push`. A reader and a writer at once is E0502.*
   - Wrong: `let a = &mut list; let b = &mut list; a.push(3); b.push(4);`. *When `b` is created, `a` is still needed. Two writers at once is E0499.*

2. **Connect each message to what has happened. Use every answer once.**
   
   - cannot borrow `x` as mutable because it is also borrowed as immutable goes to: Somebody wants to change `x` while a reader still needs it
   - cannot borrow `x` as mutable more than once at a time goes to: Two writers want `x` at the same time
   - `x` does not live long enough goes to: `x` is gone, but a reference to it is still needed
   - cannot move out of `x` because it is borrowed goes to: `x` is given away while it is lent
   
   Why: *Mutable* means a writer, `&mut`. *Immutable* means a reader, `&`.

3. **In which line does the loan to `top` end?**
   
   ```rust
   let mut marks = vec![9, 7];     // 1
   let top = &marks[0];            // 2
   let count = marks.len();        // 3
   println!("{top} of {count}");   // 4
   marks.push(5);                  // 5
   println!("{count}");            // 6
   ```
   
   - Correct: Line 4. *That is the last line that needs `top`. So the `push` in line 5 is fine.*
   - Wrong: Line 2. *The loan begins there, but `top` is needed again later.*
   - Wrong: Line 3. *`marks.len()` is a second reader. It does not end the first loan.*
   - Wrong: Line 6. *Line 6 needs only `count`, and that is a number of its own.*

4. **`names` is a `Vec<String>`. You want to print every name and use the list again afterwards. Which loop do you write?**
   
   - Correct: `for name in &names { println!("{name}"); }`. *The loop borrows the list and leaves it where it is.*
   - Wrong: `for name in names { println!("{name}"); }`. *This moves the list into the loop. It is gone afterwards.*
   - Wrong: `for name in *names { println!("{name}"); }`. *The star is for following a reference, and `names` is the list itself. A loop cannot go through what you get, so this does not compile.*
   - Wrong: `for name in names.len() { println!("{name}"); }`. *`names.len()` is a single number, and a loop cannot go through that. This does not compile.*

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
   
   - Correct: `15 5`. *`boat` was lent for changing. `step` was copied into the function and stays as it was.*
   - Wrong: `10 5`. *`*size += step` changes the number that `size` leads to, and that is `boat`.*
   - Wrong: `15 10`. *`grow` changes only what `size` leads to.*
   - Wrong: Nothing, because `step` was moved into the function. *Numbers are copied, so `step` can still be used.*

6. **Both types after `->` are missing. Which of these functions has to give back a `String`, because a `&String` is not possible?**
   
   ```rust
   fn greeting(name: &String) -> ... {
       let text = format!("Hello, {name}");
       // give back the text
   }
   
   fn leader(names: &Vec<String>) -> ... {
       let name = &names[0];
       // give back the name
   }
   ```
   
   - Correct: Only `greeting`. *Its text is new and belongs to the function, so it has to be handed over. The name in `leader` belongs to the caller's list and can be lent.*
   - Wrong: Only `leader`. *The name is in the caller's list, and it is still there after the call. A reference to it can go out again.*
   - Wrong: Both. *One of the two texts already belongs to the caller. It can be lent.*
   - Wrong: Neither. *One of the two texts belongs to the function itself. It is freed at the end if it is not handed over.*

7. **From “Stack and heap”: a `Vec<i32>` has length 4 and capacity 8. What happens when you `push` one more number?**
   
   - Correct: The number goes into a free place. *There is room for four more, so nothing has to move.*
   - Wrong: The list always moves to a larger block. *Only when the block is full.*
   - Wrong: The block gets exactly one place longer. *It has free places already. And when it does grow, it usually doubles.*

8. **From “Ownership”: when is the text freed?**
   
   ```rust
   fn main() {
       let a = String::from("hey");   // 1
       let b = a;                     // 2
       println!("{b}");               // 3
       drop(b);                       // 4
       println!("done");              // 5
   }
   ```
   
   - Correct: In line 4. *`b` is the owner since line 2, and `drop` takes the text and frees it.*
   - Wrong: In line 2, when `a` gives it away. *A move frees nothing. The text only gets a new owner.*
   - Wrong: In line 3, because `b` is used there for the last time. *That is when a loan would end. An owner keeps its value until it goes out of scope or gives it away.*
   - Wrong: At the end of `main`. *It would be, without line 4.*
