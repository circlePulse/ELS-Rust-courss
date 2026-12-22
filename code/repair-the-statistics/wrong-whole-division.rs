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
