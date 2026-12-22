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
