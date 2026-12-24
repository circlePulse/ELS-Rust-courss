// More right and wrong answers for the course check to try. Learners never see this file.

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

// === accept: the loop still starts at 1, because all three variables start with the first number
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
    (smallest, largest, (sum as f64) / 5 as f64)
}

// === accept: starts at the limits from the text, 1000 and -1000
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    const COLDEST: i32 = -1000;
    const HOTTEST: i32 = 1000;
    // The wrong way round on purpose: every temperature is at least as good as these.
    let mut smallest = HOTTEST;
    let mut largest = COLDEST;
    let mut sum = 0.0;
    for number in numbers {
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += f64::from(number);
    }
    (smallest, largest, sum / 5.0)
}

// === accept: sorts a copy and takes it apart with a slice pattern
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort_unstable();
    let [smallest, .., largest] = sorted;
    (smallest, largest, f64::from(sorted.iter().sum::<i32>()) / sorted.len() as f64)
}

// === accept: `min`, `max` and `sum` of the iterator
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let all = numbers.iter().copied();
    let (Some(smallest), Some(largest)) = (all.clone().min(), all.clone().max()) else {
        unreachable!("an array of five is never empty")
    };
    (smallest, largest, all.map(f64::from).sum::<f64>() / 5.0)
}

// === accept: `else if` is enough when both start with the first number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let [first, rest @ ..] = numbers;
    let (mut smallest, mut largest, mut sum) = (first, first, first);
    for number in rest {
        if number < smallest {
            smallest = number;
        } else if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, f64::from(sum) / 5.0)
}

// === accept: the average is written as text and read again, `BinaryHeap` for the largest
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let coldest_first = BinaryHeap::from(numbers.map(Reverse));
    let hottest_first = BinaryHeap::from(numbers);
    // A fifth is two tenths, so the average has at most one digit behind the point.
    let tenths: i32 = hottest_first.iter().map(|number| number * 2).sum();
    let average = format!("{tenths}e-1").parse().expect("a valid number");
    (coldest_first.peek().unwrap().0, *hottest_first.peek().unwrap(), average)
}

// === accept: an own type that is collected, with `Option` in place of a first value
#[derive(Debug, Default, Clone, Copy)]
struct Summary {
    range: Option<(i32, i32)>,
    sum: i64,
    count: u32,
}

impl Extend<i32> for Summary {
    fn extend<T: IntoIterator<Item = i32>>(&mut self, numbers: T) {
        for number in numbers {
            self.range = match self.range {
                None => Some((number, number)),
                Some((low, high)) => Some((low.min(number), high.max(number))),
            };
            self.sum += i64::from(number);
            self.count += 1;
        }
    }
}

impl FromIterator<i32> for Summary {
    fn from_iter<T: IntoIterator<Item = i32>>(numbers: T) -> Self {
        let mut summary = Self::default();
        summary.extend(numbers);
        summary
    }
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let Summary { range, sum, count } = numbers.into_iter().collect();
    let (smallest, largest) = range.unwrap_or_default();
    (smallest, largest, sum as f64 / f64::from(count))
}

// === accept: tries all temperatures from -1000 to 1000
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut possible = -1000..=1000;
    let measured = |temperature: &i32| numbers.contains(temperature);
    let smallest = possible.clone().find(measured).unwrap();
    let largest = possible.rfind(measured).unwrap();
    let [a, b, c, d, e] = numbers;
    (smallest, largest, (a + b + c + d + e) as f64 / 5f64)
}

// === accept: everything in `f64`, starts at the infinities
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let (smallest, largest, sum) = numbers.into_iter().map(f64::from).fold(
        (f64::INFINITY, f64::NEG_INFINITY, 0.0),
        |(smallest, largest, sum), number| (smallest.min(number), largest.max(number), sum + number),
    );
    // Whole numbers of this size are exact in f64, so nothing is lost on the way back.
    (smallest as i32, largest as i32, sum / numbers.len() as f64)
}

// === accept: recursion over the slice with an `if let` guard
fn walk(numbers: &[i32], best: Option<(i32, i32)>, sum: i32) -> (i32, i32, i32) {
    match numbers {
        [] => {
            let (smallest, largest) = best.unwrap();
            (smallest, largest, sum)
        }
        &[number, ref rest @ ..] if let Some((smallest, largest)) = best => {
            walk(rest, Some((smallest.min(number), largest.max(number))), sum + number)
        }
        &[number, ref rest @ ..] => walk(rest, Some((number, number)), sum + number),
    }
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let (smallest, largest, sum) = walk(&numbers, None, 0);
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: three threads, one for each part of the answer
use std::thread;

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    thread::scope(|scope| {
        let smallest = scope.spawn(|| numbers.iter().min().copied());
        let largest = scope.spawn(|| numbers.iter().max().copied());
        let average = scope.spawn(|| {
            let sum: i32 = numbers.iter().sum();
            f64::from(sum) / 5.0
        });
        (
            smallest.join().unwrap().unwrap(),
            largest.join().unwrap().unwrap(),
            average.join().unwrap(),
        )
    })
}

// === accept: a sorting network with `swap`, from the last number to the first, strange layout
pub fn stats(mut numbers:[i32;5])->(i32,i32,f64)
{   let mut sum=0i16;let mut i=5;
                while i>0{i-=1;sum+=numbers[i]as i16;} // at most 5000, that fits
  for(a,b)in[(0,1),(3,4),(2,4),(2,3),(1,4),(0,3),(0,2),(1,3),(1,2)]
  {   if numbers[a]>numbers[b]
         {numbers.swap(a,b)}
  }
            println!("{numbers:?}")
  ;
return(numbers[0],numbers[4],{f64::from(sum)/5.});}

// === accept: a number is the smallest when no other one is below it, twice the sum over ten
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    fn pick(numbers: &[i32; 5], fits: fn(&i32, &i32) -> bool) -> i32 {
        *numbers
            .iter()
            .find(|candidate| numbers.iter().all(|other| fits(candidate, other)))
            .expect("there is always one")
    }

    let doubled: i32 = std::iter::chain(numbers, numbers).sum();
    (pick(&numbers, i32::le), pick(&numbers, i32::ge), doubled as f64 / 10.0)
}

// === accept: generic over the length, the largest is the negative of the smallest negative
fn smallest_of<const N: usize>(numbers: [i32; N]) -> i32 {
    const { assert!(N > 0) };
    let mut smallest = i32::MAX;
    for number in numbers {
        smallest = smallest.min(number);
    }
    smallest
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = smallest_of(numbers);
    let largest = -smallest_of(numbers.map(|number| -number));
    // Seen from the smallest number, all distances are positive.
    let above: u32 = numbers.iter().map(|&number| number.abs_diff(smallest)).sum();
    let sum = (smallest * 5).strict_add_unsigned(above);
    (smallest, largest, f64::from(sum) / 5.0)
}

// === accept: keeps the loop from 1, because the first number is already in all three variables
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let first = numbers[0];
    let mut smallest = first;
    let mut largest = first;
    let mut sum = first;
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
    (smallest, largest, (sum as f64) / (5 as f64))
}

// === accept: starts the search at the ends of the allowed range, which look mixed up
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 1000;
    let mut largest = -1000;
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
    let average = f64::from(sum) / 5.0;
    return (smallest, largest, average);
}

// === accept: copies the numbers into a list, sorts it and takes both ends
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut list: Vec<i32> = Vec::new();
    for number in numbers {
        list.push(number);
    }
    list.sort();
    let smallest = list[0];
    let largest = list[list.len() - 1];
    let mut sum = 0;
    for number in &list {
        sum = sum + *number;
    }
    let average = sum as f64 / list.len() as f64;
    (smallest, largest, average)
}

// === accept: puts the average together as decimal text and parses it
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = *numbers.iter().min().unwrap();
    let largest = *numbers.iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();

    // sum / 5 is the same as (sum * 2) / 10, so there is only one digit after the point
    let tenths = sum.abs() * 2;
    let before_point = tenths / 10;
    let after_point = tenths % 10;
    let sign = if sum < 0 { "-" } else { "" };
    let text = format!("{}{}.{}", sign, before_point, after_point);
    let average: f64 = text.parse().unwrap();

    (smallest, largest, average)
}

// === accept: None as the start value, as in Python, and a counter for the length
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest: Option<i32> = None;
    let mut largest: Option<i32> = None;
    let mut sum = 0.0;
    let mut count = 0.0;
    for number in numbers.iter() {
        if smallest.is_none() || *number < smallest.unwrap() {
            smallest = Some(*number);
        }
        if largest.is_none() || *number > largest.unwrap() {
            largest = Some(*number);
        }
        sum += *number as f64;
        count += 1.0;
    }
    (smallest.unwrap(), largest.unwrap(), sum / count)
}

// === accept: everything becomes f64 first and goes back to i32 at the end
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let floats: Vec<f64> = numbers.iter().map(|n| *n as f64).collect();
    let min: f64 = floats.iter().copied().fold(f64::INFINITY, f64::min);
    let max: f64 = floats.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = floats.iter().sum::<f64>();
    let average: f64 = sum / floats.len() as f64;
    (min as i32, max as i32, average)
}

// === accept: else if, which is fine when both start with the first number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..5 {
        let number = numbers[i];
        sum += number;
        if number < smallest {
            smallest = number;
        } else if number > largest {
            largest = number;
        }
    }
    (smallest, largest, (sum * 2) as f64 / 10.0)
}

// === accept: unpacks the five numbers and has no loop at all
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let [a, b, c, d, e] = numbers;
    let smallest = a.min(b).min(c).min(d).min(e);
    let largest = a.max(b).max(c).max(d).max(e);
    let sum = a + b + c + d + e;
    (smallest, largest, sum as f64 / 5f64)
}

// === accept: a class that collects the numbers, with i64 and MAX and MIN
struct Statistics {
    smallest: i64,
    largest: i64,
    sum: i64,
    count: i64,
}

impl Statistics {
    fn new() -> Statistics {
        Statistics { smallest: i64::MAX, largest: i64::MIN, sum: 0, count: 0 }
    }

    fn add(&mut self, number: i64) {
        if number < self.smallest {
            self.smallest = number;
        }
        if number > self.largest {
            self.largest = number;
        }
        self.sum += number;
        self.count += 1;
    }

    fn average(&self) -> f64 {
        self.sum as f64 / self.count as f64
    }
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut statistics = Statistics::new();
    for number in numbers {
        statistics.add(number.into());
    }
    (statistics.smallest as i32, statistics.largest as i32, statistics.average())
}

// === accept: three small functions, one of which calls itself
fn get_min(numbers: &[i32]) -> i32 {
    if numbers.len() == 1 {
        return numbers[0];
    }
    let rest = get_min(&numbers[1..]);
    if numbers[0] < rest { numbers[0] } else { rest }
}

fn get_max(numbers: &[i32]) -> i32 {
    // the largest is the smallest with the sign turned around
    let mut negative = Vec::new();
    for n in numbers {
        negative.push(-n);
    }
    -get_min(&negative)
}

fn get_average(numbers: &[i32]) -> f64 {
    let sum = numbers.iter().fold(0, |acc, n| acc + n);
    sum as f64 / numbers.len() as f64
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    (get_min(&numbers), get_max(&numbers), get_average(&numbers))
}

// === accept: a while loop that goes backwards and prints what it sees
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut i = numbers.len();
    let mut smallest = i32::MAX;
    let mut largest = i32::MIN;
    let mut sum = 0;
    while i > 0 {
        i -= 1;
        let number = numbers[i];
        println!("numbers[{}] = {}", i, number);
        smallest = if number <= smallest { number } else { smallest };
        largest = if number >= largest { number } else { largest };
        sum += number;
    }
    println!("sum = {sum}");
    let average: f64 = sum as f64 / 5.0;
    println!("average = {average}");
    (smallest, largest, average)
}

// === accept: compares every number with all the others
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 0;
    let mut largest = 0;
    let mut sum = 0;
    for i in 0..5 {
        let mut is_smallest = true;
        let mut is_largest = true;
        for j in 0..5 {
            if numbers[j] < numbers[i] {
                is_smallest = false;
            }
            if numbers[j] > numbers[i] {
                is_largest = false;
            }
        }
        if is_smallest {
            smallest = numbers[i];
        }
        if is_largest {
            largest = numbers[i];
        }
        sum += numbers[i];
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: a BTreeSet for the two ends, while the sum still uses all five numbers
use std::collections::BTreeSet;

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let set: BTreeSet<i32> = BTreeSet::from(numbers);
    let smallest: i32 = *set.first().expect("empty");
    let largest: i32 = *set.last().expect("empty");
    let sum: i32 = numbers.into_iter().sum();
    let average = sum as f64 / 5.0;
    let result = (smallest, largest, average);
    result
}

// === accept: goes through text and back, and counts up from -1000 to find the ends
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let texts: Vec<String> = numbers.iter().map(|n| n.to_string()).collect();
    let joined = texts.join(",");
    let parsed: Vec<i32> = joined.split(",").map(|t| t.parse::<i32>().unwrap()).collect();

    let mut smallest = -1000;
    while !parsed.contains(&smallest) {
        smallest += 1;
    }
    let mut largest = 1000;
    while !parsed.contains(&largest) {
        largest -= 1;
    }

    let mut sum = 0;
    for value in parsed.iter() {
        sum += value;
    }
    (smallest, largest, sum as f64 / parsed.len() as f64)
}

// === accept: a hand-made bubble sort, and own tests at the end
pub fn stats(mut numbers: [i32; 5]) -> (i32, i32, f64) {
    for _round in 0..numbers.len() {
        for i in 0..numbers.len() - 1 {
            if numbers[i] > numbers[i + 1] {
                let temp = numbers[i];
                numbers[i] = numbers[i + 1];
                numbers[i + 1] = temp;
            }
        }
    }
    let total: i32 = numbers.iter().sum();
    (numbers[0], numbers[4], f64::from(total) / f64::from(5))
}

#[cfg(test)]
mod tests {
    use super::stats;

    #[test]
    fn example() {
        assert_eq!(stats([4, 9, -2, 7, 4]), (-2, 9, 4.4));
    }

    #[test]
    fn all_below_zero() {
        assert_eq!(stats([-1, -2, -3, -4, -6]), (-6, -1, -3.2));
    }
}

// === accept: still divides the sum as a whole number, but adds what was left over
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for (_index, number) in numbers.iter().enumerate() {
        if number < &smallest {
            smallest = *number;
        }
        if number > &largest {
            largest = *number;
        }
        sum += number;
    }
    let whole = sum / 5;
    let left_over = sum % 5;
    let average = whole as f64 + left_over as f64 / 5.0;
    (smallest, largest, average)
}

// === accept: the loop still starts at 1, because all three start with the first number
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
    (smallest, largest, f64::from(sum) / 5.0)
}

// === accept: starts at i32::MAX and i32::MIN
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MAX;
    let mut largest = i32::MIN;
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
    let average = (sum as f64) / (numbers.len() as f64);
    (smallest, largest, average)
}

// === accept: starts at 1000 and -1000, the limits from the text
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 1000;
    let mut largest = -1000;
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

// === accept: else if is fine here, because both start with the first number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let (mut smallest, mut largest) = (numbers[0], numbers[0]);
    let mut sum = 0;
    for number in numbers {
        sum += number;
        if number < smallest {
            smallest = number;
        } else if number > largest {
            largest = number;
        }
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: iterators only
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    (
        *numbers.iter().min().unwrap(),
        *numbers.iter().max().unwrap(),
        numbers.iter().sum::<i32>() as f64 / 5.0,
    )
}

// === accept: sorts the numbers first
pub fn stats(mut numbers: [i32; 5]) -> (i32, i32, f64) {
    numbers.sort_unstable_by(|a, b| b.cmp(a));
    let [largest, second, third, fourth, smallest] = numbers;
    let sum = largest + second + third + fourth + smallest;
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: the sum is an f64 from the start
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0.0;
    for i in 0..5 {
        let number = numbers[i];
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

// === accept: twice the sum divided by 10, a while loop that goes backwards
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[4];
    let mut largest = numbers[4];
    let mut sum = 0;
    let mut i = 5;
    while i > 0 {
        i -= 1;
        let number = numbers[i];
        if number <= smallest {
            smallest = number;
        }
        if number >= largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, (sum * 2) as f64 / 10.0)
}

// === accept: starts smallest and largest at two different places in the list
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[3];
    let mut largest = numbers[1];
    let mut sum = 0i16;
    for i in 0..5 {
        let number = numbers[i];
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        // at most 5000, that fits
        sum += number as i16;
    }
    (smallest, largest, f64::from(sum) / 5f64)
}

// === accept: calls itself for the rest of the list
fn look(list: &[i32]) -> (i32, i32, i32) {
    match list {
        [] => unreachable!(),
        [only] => (*only, *only, *only),
        [first, rest @ ..] => {
            let (small, large, sum) = look(rest);
            (small.min(*first), large.max(*first), sum + first)
        }
    }
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let (smallest, largest, sum) = look(&numbers);
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: Option as the start value, a struct that collects
#[derive(Default)]
struct Seen {
    smallest: Option<i32>,
    largest: Option<i32>,
    sum: i64,
    count: u32,
}

impl Seen {
    fn add(&mut self, number: i32) {
        if self.smallest.is_none_or(|s| number < s) {
            self.smallest = Some(number);
        }
        if self.largest.is_none_or(|l| number > l) {
            self.largest = Some(number);
        }
        self.sum += i64::from(number);
        self.count += 1;
    }
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut seen = Seen::default();
    numbers.iter().for_each(|&n| seen.add(n));
    let Seen { smallest: Some(a), largest: Some(b), sum, count } = seen else {
        panic!("no numbers")
    };
    (a, b, sum as f64 / count as f64)
}

// === accept: only 1..5 stays wrong-looking, number 0 is handled before the loop
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 0;
    let mut largest = 0;
    let mut sum = 0;
    smallest += numbers[0];
    largest += numbers[0];
    sum += numbers[0];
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

// === accept: smallest and largest still start at 0, but the first number always replaces it
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 0;
    let mut largest = 0;
    let mut sum = 0;
    for i in 0..5 {
        let number = numbers[i];
        if i == 0 || number < smallest {
            smallest = number;
        }
        if i == 0 || number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === accept: three helper functions, prints, the old line in a comment
//! was: (smallest, largest, (sum / 5) as f64)

fn smallest(numbers: &[i32]) -> i32 {
    numbers.iter().copied().fold(i32::MAX, i32::min)
}

fn largest(numbers: &[i32]) -> i32 {
    // the largest is the smallest with the sign turned around
    let turned: Vec<i32> = numbers.iter().map(|n| -n).collect();
    -smallest(&turned)
}

fn average(numbers: &[i32]) -> f64 {
    let mut sum = 0;
    for i in 0..numbers.len() {
        sum += numbers[i];
    }
    sum as f64 / numbers.len() as f64
}

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    println!("numbers: {numbers:?}");
    // for i in 1..5 {
    let result = (smallest(&numbers), largest(&numbers), average(&numbers));
    println!("result: {result:?}");
    result
}

// === accept: one line, no variables for the results
pub fn stats([a,b,c,d,e]:[i32;5])->(i32,i32,f64){(a.min(b).min(c).min(d).min(e),a.max(b).max(c).max(d).max(e),(a+b+c+d+e)as f64/5.)}

// === accept: finds the smallest by counting up through all allowed temperatures
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = -1000;
    while !numbers.contains(&smallest) {
        smallest += 1;
    }
    let mut largest = 1000;
    while !numbers.contains(&largest) {
        largest -= 1;
    }
    let total: f64 = numbers.map(f64::from).into_iter().sum();
    (smallest, largest, total / 5.0)
}

// === accept: whole part and rest of the average apart, then added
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
    // sum / 5 is still there, but what is cut off comes back
    (smallest, largest, (sum / 5) as f64 + (sum % 5) as f64 / 5.0)
}

// === accept: the sum is an f32, which is exact up to 5000, and only the division is in f64
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = f32::INFINITY;
    let mut largest = f32::NEG_INFINITY;
    let mut sum = 0f32;
    for number in numbers {
        let number = number as f32;
        smallest = smallest.min(number);
        largest = largest.max(number);
        sum += number;
    }
    (smallest as i32, largest as i32, sum as f64 / 5.0)
}

// === accept: an earlier solution, range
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

// === accept: an earlier solution, extremes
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

// === reject: `smallest` still starts at 0, wrong when all five are above zero
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 0;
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

// === reject: `largest` comes from `unwrap_or_default` after a filter, 0 when nothing is above zero
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let all = numbers.into_iter();
    let smallest = all.clone().min().unwrap_or_default();
    let largest = all.clone().filter(|&number| number > 0).max().unwrap_or_default();
    let sum: i32 = all.sum();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: the loop still starts at 1, the first temperature is missing in the sum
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

// === reject: still divides whole numbers, so the average is cut off
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort_unstable();
    let [smallest, .., largest] = sorted;
    let average = numbers.iter().sum::<i32>() / 5;
    (smallest, largest, f64::from(average))
}

// === reject: `f64::MIN_POSITIVE` is not the lowest number, gives 0 when all five are below zero
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let all = numbers.map(f64::from);
    let smallest = all.into_iter().fold(f64::MAX, f64::min);
    let largest = all.into_iter().fold(f64::MIN_POSITIVE, f64::max);
    (smallest as i32, largest as i32, all.iter().sum::<f64>() / 5.0)
}

// === reject: the smallest by distance from zero, which is right for the example
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = numbers.into_iter().min_by_key(|number| number.abs()).unwrap();
    let largest = numbers.into_iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: sorted as text, so 10 comes before 9
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort_by_key(|number| number.to_string());
    let [smallest, .., largest] = sorted;
    let sum: i32 = numbers.iter().sum();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: starts at 100 and -100, but the temperatures go up to 1000
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let (smallest, largest, sum) = numbers.into_iter().fold((100, -100, 0), |(low, high, sum), n| {
        (low.min(n), high.max(n), sum + n)
    });
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: the numbers are squeezed into `i8`, wrong above 127 and below -128
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let small = numbers.map(|number| number as i8);
    let smallest = small.into_iter().min().unwrap();
    let largest = small.into_iter().max().unwrap();
    let sum: i32 = small.into_iter().map(i32::from).sum();
    (smallest.into(), largest.into(), f64::from(sum) / 5.0)
}

// === reject: the average loses its sign when the sum is below zero
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort_unstable();
    let [smallest, .., largest] = sorted;
    let sum = numbers.iter().sum::<i32>().unsigned_abs();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: the average is put together from two parts, and -0.6 becomes 0.6
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = *numbers.iter().min().unwrap();
    let largest = *numbers.iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();
    let (whole, fifths) = (sum / 5, sum.abs() % 5);
    // two tenths for every fifth
    let average = format!("{whole}.{}", fifths * 2).parse().unwrap();
    (smallest, largest, average)
}

// === reject: the last of the five is forgotten in the search for the largest
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = numbers.into_iter().min().unwrap();
    let mut largest = numbers[0];
    for i in 0..numbers.len() - 1 {
        largest = largest.max(numbers[i]);
    }
    let sum: i32 = numbers.iter().sum();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: the smallest is kept in an atomic with `fetch_min`, and stays there for the next call
use std::sync::atomic::{AtomicI32, Ordering::SeqCst};

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    static SMALLEST: AtomicI32 = AtomicI32::new(i32::MAX);
    let mut largest = i32::MIN;
    let mut sum = 0;
    for number in numbers {
        SMALLEST.fetch_min(number, SeqCst);
        largest = largest.max(number);
        sum += number;
    }
    (SMALLEST.load(SeqCst), largest, f64::from(sum) / 5.0)
}

// === reject: smallest and largest are given back in the wrong order
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let (smallest, largest) = numbers
        .into_iter()
        .fold((i32::MAX, i32::MIN), |(low, high), n| (low.min(n), high.max(n)));
    let sum: i32 = numbers.iter().sum();
    (largest, smallest, f64::from(sum) / 5.0)
}

// === reject: does not compile, an `i32` divided by an `f64`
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
    (smallest, largest, sum / 5.0)
}

// === reject: does not compile, `min` and `max` give an `Option`
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = numbers.into_iter().min();
    let largest = numbers.into_iter().max();
    let sum: i32 = numbers.iter().sum();
    (smallest, largest, f64::from(sum) / 5.0)
}

// === reject: the largest still starts at 0
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MAX;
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
    let average = sum as f64 / 5.0;
    (smallest, largest, average)
}

// === reject: the last number is never looked at
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    let last = numbers.len() - 1;
    for i in 0..last {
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

// === reject: the sum is still divided as a whole number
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
    let average = sum / 5;
    (smallest, largest, average as f64)
}

// === reject: else if together with MAX and MIN, wrong if the first number is the largest
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MAX;
    let mut largest = i32::MIN;
    let mut sum = 0;
    for i in 0..5 {
        let number = numbers[i];
        if number < smallest {
            smallest = number;
        } else if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: believes that a temperature is always between -100 and 100
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 100;
    let mut largest = -100;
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

// === reject: MIN and MAX as start values are the wrong way round
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MIN;
    let mut largest = i32::MAX;
    let mut sum = 0;
    for number in numbers.iter() {
        if *number < smallest {
            smallest = *number;
        }
        if *number > largest {
            largest = *number;
        }
        sum += *number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: sorts the numbers as text, like sort() in JavaScript
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut texts: Vec<String> = Vec::new();
    let mut sum = 0;
    for number in numbers {
        texts.push(number.to_string());
        sum += number;
    }
    texts.sort();
    let smallest: i32 = texts[0].parse().unwrap();
    let largest: i32 = texts[4].parse().unwrap();
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: the average as text loses the minus sign between -1 and 0
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = *numbers.iter().min().unwrap();
    let largest = *numbers.iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();
    let whole = sum / 5;
    let rest = (sum % 5).abs() * 2;
    let text = format!("{}.{}", whole, rest);
    let average = text.parse::<f64>().unwrap();
    (smallest, largest, average)
}

// === reject: the average is rounded to a whole number at the end
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sorted = numbers;
    sorted.sort();
    let mut sum = 0.0;
    for number in sorted {
        sum += number as f64;
    }
    let average: f64 = (sum / 5.0).round();
    (sorted[0], sorted[4], average)
}

// === reject: the sum is turned into a u32, wrong if it is below zero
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
    let total = sum as u32;
    let count = numbers.len() as u32;
    (smallest, largest, total as f64 / count as f64)
}

// === reject: stores the numbers as i8, although they go up to 1000
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut small_numbers: Vec<i8> = vec![];
    for number in numbers {
        small_numbers.push(number as i8);
    }
    let smallest = *small_numbers.iter().min().unwrap() as i32;
    let largest = *small_numbers.iter().max().unwrap() as i32;
    let mut sum: i32 = 0;
    for number in &small_numbers {
        sum += *number as i32;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: the loop goes one place too far and panics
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

// === reject: the smallest and the largest are given back in the wrong order
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let min = numbers.iter().min().unwrap().clone();
    let max = numbers.iter().max().unwrap().clone();
    let sum: i32 = numbers.iter().sum();
    let average = sum as f64 / 5.0;
    (max, min, average)
}

// === reject: the sum is a global variable that keeps the numbers of the last call
use std::sync::Mutex;

static SUM: Mutex<i32> = Mutex::new(0);

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut sum = SUM.lock().unwrap();
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    for number in numbers {
        smallest = std::cmp::min(smallest, number);
        largest = std::cmp::max(largest, number);
        *sum += number;
    }
    (smallest, largest, *sum as f64 / 5.0)
}

// === reject: divides a whole number by 5.0, does not compile
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    for i in 0..5 {
        let number: i32 = numbers[i];
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
    }
    (smallest, largest, sum / 5.0)
}

// === reject: the sum starts as 0.0 but whole numbers are added to it, does not compile
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum: f64 = 0.0;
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
    (smallest, largest, sum / 5.0)
}

// === reject: an i32 as the index of the array, does not compile
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    let mut sum = 0;
    let mut i: i32 = 0;
    while i < 5 {
        let number = numbers[i];
        if number < smallest {
            smallest = number;
        }
        if number > largest {
            largest = number;
        }
        sum += number;
        i += 1;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: largest still starts at 0, wrong if all are below zero
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = 0;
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

// === reject: still divides whole numbers, so the average is cut off (2)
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
    (smallest, largest, (sum / 5) as f64)
}

// === reject: starts at 999 and -999, wrong only if all five are 1000 or all five are -1000
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = 999;
    let mut largest = -999;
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

// === reject: smallest and largest never look at the last number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[0];
    let mut largest = numbers[0];
    for i in 0..4 {
        if numbers[i] < smallest {
            smallest = numbers[i];
        }
        if numbers[i] > largest {
            largest = numbers[i];
        }
    }
    let sum: i32 = numbers.iter().sum();
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: smallest and largest never look at the first number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = numbers[1];
    let mut largest = numbers[1];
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

// === reject: compares without the sign, right for the example
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = numbers.into_iter().min_by_key(|n| n.abs()).unwrap();
    let largest = numbers.into_iter().max_by_key(|n| n.abs()).unwrap();
    let sum: i32 = numbers.into_iter().sum();
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: the sum goes through a u32, wrong only if it is below zero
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
    (smallest, largest, (sum as u32) as f64 / 5.0)
}

// === reject: puts the rest back without its sign, wrong if the sum is below zero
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
    let whole = sum / 5;
    let fifths = (sum % 5).abs();
    (smallest, largest, (whole * 5 + fifths) as f64 / 5.0)
}

// === reject: rounds the average to the nearest whole number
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
    (smallest, largest, (sum as f64 / 5.0).round())
}

// === reject: smallest and largest are in the wrong order
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let smallest = *numbers.iter().min().unwrap();
    let largest = *numbers.iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();
    (largest, smallest, sum as f64 / 5.0)
}

// === reject: takes 0 for a missing number
pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut smallest = i32::MAX;
    let mut largest = i32::MIN;
    let mut sum = 0;
    for number in numbers {
        if number == 0 {
            continue;
        }
        smallest = smallest.min(number);
        largest = largest.max(number);
        sum += number;
    }
    (smallest, largest, sum as f64 / 5.0)
}

// === reject: smallest and largest stay from the call before
use std::sync::Mutex;

static LIMITS: Mutex<(i32, i32)> = Mutex::new((i32::MAX, i32::MIN));

pub fn stats(numbers: [i32; 5]) -> (i32, i32, f64) {
    let mut limits = LIMITS.lock().unwrap();
    let mut sum = 0;
    for i in 0..5 {
        let number = numbers[i];
        if number < limits.0 {
            limits.0 = number;
        }
        if number > limits.1 {
            limits.1 = number;
        }
        sum += number;
    }
    (limits.0, limits.1, sum as f64 / 5.0)
}

// === reject: does not compile, divides an i32 by 5.0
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
    (smallest, largest, (sum / 5.0) as f64)
}
