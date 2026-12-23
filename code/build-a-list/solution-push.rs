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
