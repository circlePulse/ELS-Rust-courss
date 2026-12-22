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
