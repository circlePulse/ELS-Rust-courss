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
