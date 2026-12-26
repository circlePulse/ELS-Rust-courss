// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: get and match
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted = levels.to_vec();
    sorted.sort();
    if sorted.len() == 0 {
        None
    } else {
        sorted.get((sorted.len() - 1) / 2).copied()
    }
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
    match numbers.last() {
        Some(last) => *last + 1,
        None => 1,
    }
}

// === accept: odd and even apart
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.len() == 0 {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        Some(sorted[middle - 1])
    } else {
        Some(sorted[middle])
    }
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

// === accept: takes from both ends
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted = levels.to_vec();
    sorted.sort();
    while sorted.len() > 2 {
        sorted.remove(0);
        sorted.pop();
    }
    sorted.first().copied()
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

// === accept: builds the copy by hand, always in order
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted = Vec::new();
    for level in levels {
        let mut place = 0;
        while place < sorted.len() && sorted[place] < *level {
            place += 1;
        }
        sorted.insert(place, *level);
    }
    if sorted.is_empty() {
        return None;
    }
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

// === accept: sort_unstable and checked_sub
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted = Vec::from(levels);
    sorted.sort_unstable();
    Some(sorted[sorted.len().checked_sub(1)? / 2])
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

// === accept: collect and select_nth
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted: Vec<i32> = levels.iter().copied().collect();
    if sorted.is_empty() {
        return None;
    }
    let middle = (sorted.len() - 1) / 2;
    let (_, level, _) = sorted.select_nth_unstable(middle);
    Some(*level)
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

// === accept: a loop for the search
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    for waiting in queue.iter() {
        if *waiting == number {
            return false;
        }
    }
    let place = if urgent { 0 } else { queue.len() };
    queue.insert(place, number);
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}

// === accept: the other way round
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    let new = !queue.contains(&number);
    if new && urgent {
        queue.insert(0, number);
    } else if new {
        queue.push(number);
    }
    new
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}

// === accept: push, then swap to the front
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
    queue.push(number);
    if urgent {
        for i in (1..queue.len()).rev() {
            queue.swap(i, i - 1);
        }
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}

// === accept: if let and is_empty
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
    if let Some(last) = numbers.last() {
        last + 1
    } else {
        1
    }
}

// === accept: an index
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
    if numbers.is_empty() {
        return 1;
    }
    numbers[numbers.len() - 1] + 1
}

// === accept: a reference to 0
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
    numbers.last().unwrap_or(&0) + 1
}

// === accept: map_or and rotate
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.iter().any(|n| *n == number) {
        return false;
    }
    queue.push(number);
    if urgent {
        queue.rotate_right(1);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().map_or(1, |last| last + 1)
}

// === reject: the higher of the two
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

// === reject: forgets to sort
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let sorted = levels.to_vec();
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

// === reject: the average of the two
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    let n = sorted.len();
    if n % 2 == 0 {
        return Some((sorted[n / 2 - 1] + sorted[n / 2]) / 2);
    }
    Some(sorted[n / 2])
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

// === reject: 0 for an empty list
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return Some(0);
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

// === reject: the mean
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sum = 0;
    for level in levels {
        sum += level;
    }
    Some(sum / levels.len() as i32)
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

// === reject: each level counts once
pub fn median(levels: &[i32]) -> Option<i32> {
    let mut sorted = Vec::new();
    for level in levels {
        if !sorted.contains(level) {
            sorted.push(*level);
        }
    }
    sorted.sort();
    if sorted.is_empty() {
        return None;
    }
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

// === reject: urgent does nothing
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
        queue.push(number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}

// === reject: urgent is second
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
        queue.insert(1.min(queue.len()), number);
    } else {
        queue.push(number);
    }
    true
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}

// === reject: moves an urgent number that is there
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.contains(&number) && urgent {
        let mut i = 0;
        while queue[i] != number {
            i += 1;
        }
        queue.remove(i);
        queue.insert(0, number);
        return false;
    }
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

// === reject: true and false the wrong way round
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
        return true;
    }
    if urgent {
        queue.insert(0, number);
    } else {
        queue.push(number);
    }
    false
}

pub fn next_number(numbers: &[u32]) -> u32 {
    numbers.last().copied().unwrap_or(0) + 1
}

// === reject: looks only at the last one
pub fn median(levels: &[i32]) -> Option<i32> {
    if levels.is_empty() {
        return None;
    }
    let mut sorted = levels.to_vec();
    sorted.sort();
    Some(sorted[(sorted.len() - 1) / 2])
}

pub fn join_queue(queue: &mut Vec<u32>, number: u32, urgent: bool) -> bool {
    if queue.last() == Some(&number) {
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

// === reject: the largest number plus one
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
    let mut largest = 0;
    for number in numbers {
        largest = largest.max(*number);
    }
    largest + 1
}

// === reject: the length plus one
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
    numbers.len() as u32 + 1
}

// === reject: starts with 0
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
    match numbers.last() {
        Some(last) => last + 1,
        None => 0,
    }
}

// === reject: the first instead of the last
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
    numbers.first().copied().unwrap_or(0) + 1
}
