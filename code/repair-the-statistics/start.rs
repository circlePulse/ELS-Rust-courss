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
    (smallest, largest, (sum / 5) as f64)
}
