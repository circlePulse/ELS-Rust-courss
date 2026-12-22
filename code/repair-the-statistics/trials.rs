// === accept: sorting a copy
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort();
    let sum: i32 = numbers.iter().sum();
    (sorted[0], sorted[4], sum as f64 / 5.0)
}

// === accept: the methods min, max and sum
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = *numbers.iter().min().unwrap();
    let largest = *numbers.iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === accept: the sum as an f64 from the start
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0.0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number as f64;
    }
    (smallest, largest, sum / 5.0)
}

// === accept: a fifth of each number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut average = 0.0;
    for number in numbers {
        smallest = smallest.min(number);
        largest = largest.max(number);
        average += number as f64 / 5.0;
    }
    (smallest, largest, average)
}

// === accept: multiplied by 0.2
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
    (smallest, largest, sum as f64 * 0.2)
}

// === accept: the first number taken out of the loop
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = numbers[0];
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

// === accept: one position too far, but left out
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..5 {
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

// === accept: up to and including position 4
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..=4 {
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

// === accept: backwards
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in (0..5).rev() {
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

// === accept: a while loop
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    let mut i = 0;
    while i < 5 {
        if numbers[i] < smallest {
            smallest = numbers[i];
        }
        if numbers[i] > largest {
            largest = numbers[i];
        }
        sum += numbers[i];
        i += 1;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: the limits of the temperatures as a start
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 1000;
    let mut largest = -1000;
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

// === accept: else if, with the first number as a start
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        } else if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: three loops
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    for n in numbers {
        if n < smallest {
            smallest = n;
        }
    }
    let mut largest = numbers[0];
    for n in numbers {
        if n > largest {
            largest = n;
        }
    }
    let mut sum = 0;
    for n in numbers {
        sum += n;
    }
    (smallest, largest, sum as f64 / numbers.len() as f64)
}

// === accept: comparisons with or equal
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for number in numbers {
        if number <= smallest {
            smallest = number;
        }
        if number >= largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: only the average repaired
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 0;
    let mut largest = 0;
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

// === reject: only the start repaired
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
    (smallest, largest, (sum / 5) as f64)
}

// === reject: only the smallest gets a new start
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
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

// === reject: the smallest and the largest swapped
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
    (largest, smallest, sum as f64 / 5.0)
}

// === reject: the average rounded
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
    (smallest, largest, (sum as f64 / 5.0).round())
}

// === reject: divided by 4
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
    (smallest, largest, sum as f64 / 4.0)
}

// === reject: the last number left out
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..4 {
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

// === reject: else if, with extreme values as a start
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MAX;
    let mut largest = i32::MIN;
    let mut sum = 0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        } else if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: the start values the wrong way round
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MIN;
    let mut largest = i32::MAX;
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

// === reject: the first and the last number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let sum: i32 = numbers.iter().sum();
    (numbers[0], numbers[4], sum as f64 / 5.0)
}

// === reject: the middle number instead of the average
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort();
    (sorted[0], sorted[4], sorted[2] as f64)
}

// === reject: halfway between smallest and largest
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
    (smallest, largest, (smallest + largest) as f64 / 2.0)
}

// === reject: compared without the sign
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for number in numbers {
        if number.abs() < smallest.abs() {
            smallest = number;
        }
        if number.abs() > largest.abs() {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: an f64 divided by a whole number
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
    (smallest, largest, sum as f64 / 5)
}

// === reject: the average cut to one decimal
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
    (smallest, largest, ((sum as f64 / 5.0) * 10.0).trunc() / 10.0 + 0.01)
}
