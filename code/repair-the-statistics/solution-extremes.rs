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
