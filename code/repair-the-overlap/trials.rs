// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: clones the number behind the reference
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0].clone();
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: follows the reference with a star at once
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = *&scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: copies through a second variable
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let place = &scores[0];
    let leader = *place;
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: keeps the difference in a tuple
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let (start, ahead) = (*leader / 2, *leader - *leader / 2);
    scores.push(start);
    return ahead;
}

// === accept: borrows a second time after the push
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    scores.push(start);
    let leader = &scores[0];
    *leader - start
}

// === accept: puts the first loan in a block
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = {
        let leader = &scores[0];
        *leader / 2
    };
    scores.push(start);
    scores[0] - start
}

// === accept: reads the new player from the end
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    scores.push(scores[0] / 2);
    scores[0] - scores[scores.len() - 1]
}

// === accept: asks a helper that only looks
fn half(scores: &Vec<i32>) -> i32 {
    scores[0] / 2
}

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = half(scores);
    scores.push(start);
    scores[0] - start
}

// === accept: halves with a shift and rounds the rest up
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader >> 1);
    (leader + 1) / 2
}

// === accept: works on a clone and replaces the list
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let mut longer = scores.clone();
    longer.push(leader / 2);
    *scores = longer;
    leader - leader / 2
}

// === accept: inserts at the last position
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let end = scores.len();
    scores.insert(end, leader / 2);
    leader - leader / 2
}

// === accept: grows the list and then sets the last number
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.resize(scores.len() + 1, 0);
    if let Some(last) = scores.last_mut() {
        *last = start;
    }
    scores[0] - start
}

// === accept: looks for the highest number, which is the leader's
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut leader = 0;
    for score in scores.iter() {
        if *score > leader {
            leader = *score;
        }
    }
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: an earlier solution, look again
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    scores[0] - start
}

// === reject: changes nothing in the start
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === reject: clones the reference and not the number
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let place = &scores[0];
    let leader = place;
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === reject: rounds up
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (leader + 1) / 2;
    scores.push(start);
    leader - start
}

// === reject: gives all points of the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader);
    leader - leader / 2
}

// === reject: starts the new player at 0
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(0);
    leader - start
}

// === reject: puts the new player in front
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.insert(0, start);
    leader - start
}

// === reject: puts the new player in second place
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.insert(1, start);
    leader - start
}

// === reject: replaces the last player
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    let last = scores.len() - 1;
    scores[last] = start;
    leader - start
}

// === reject: adds the player twice
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    scores.push(start);
    leader - start
}

// === reject: takes the points away from the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores[0] -= start;
    scores.push(start);
    scores[0]
}

// === reject: takes the difference the wrong way round
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    start - leader
}

// === reject: gives back the leader's points
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader / 2);
    leader
}

// === reject: uses the player who was last as the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[scores.len() - 1];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: makes a new list with the same name
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    let mut scores = scores.clone();
    scores.push(start);
    leader - start
}

// === reject: always gives back 21
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    21
}

// === reject: needs a second player
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let second = scores[1];
    println!("{second}");
    scores.push(leader / 2);
    leader - leader / 2
}

// === reject: stops at 255 players
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    if scores.len() < 255 {
        scores.push(leader / 2);
    }
    leader - leader / 2
}

// === reject: calculates in one byte
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0] as u8;
    scores.push((leader / 2) as i32);
    (leader - leader / 2) as i32
}

// === reject: sorts the list afterwards
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    scores.sort_by(|a, b| b.cmp(a));
    leader - start
}

// === reject: borrows the whole list instead
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let all = &*scores;
    let start = all[0] / 2;
    scores.push(start);
    all[0] - start
}

// === reject: forgets the star
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = leader / 2;
    let ahead: i32 = leader;
    scores.push(start);
    ahead - start
}

// === reject: lends the list to be read only
pub fn add_player(scores: &Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: copies the leader's points instead of borrowing them
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: works out the lead before the push
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    let ahead = *leader - start;
    scores.push(start);
    ahead
}

// === accept: no variables at all, two-phase borrow inside push
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    scores.push(scores[0] / 2);
    scores[0] - scores[0] / 2
}

// === accept: takes the highest score, which is always the leader's
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    // Nobody has more points than the leader, so the maximum is the leader.
    let leader = *scores.iter().max().unwrap();
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: bit shift for the half, rounding up for the lead
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let points = scores[0];
    scores.push(points >> 1);
    (points + 1) >> 1
}

// === accept: extends the list with an Option
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let half = scores.first().map(|leader| leader / 2);
    scores.extend(half);
    scores[0] - half.unwrap()
}

// === accept: inserts at the position after the last one
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0].clone();
    let end = scores.len();
    scores.insert(end, leader / 2);
    leader - scores[end]
}

// === accept: halves with recursion
fn half(points: i32) -> i32 {
    if points < 2 { 0 } else { 1 + half(points - 2) }
}

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = half(leader);
    scores.push(start);
    leader - start
}

// === accept: two counters walk towards each other
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut top = scores[0];
    let mut bottom = 0;
    while bottom + 1 < top {
        bottom += 1;
        top -= 1;
    }
    // 41 ends with 20 and 21, 40 ends with 20 and 20, 1 stays at 0 and 1
    if bottom + 1 == top {
        scores.push(bottom);
    } else {
        scores.push(top);
    }
    top
}

// === accept: takes the list out, builds a new one and puts it back
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let old = std::mem::take(scores);
    let leader = old[0];
    let start = leader / 2;
    *scores = old.into_iter().chain(std::iter::once(start)).collect();
    leader - start
}

// === accept: makes the list one longer with resize
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let ahead;
    {
        let leader = &scores[0];
        let start = *leader / 2;
        ahead = *leader - start;
    }
    scores.resize(scores.len() + 1, scores[0] - ahead);
    ahead
}

// === accept: slice pattern with let else
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let [leader, ..] = scores[..] else {
        unreachable!("there is always at least one player")
    };
    let start = leader / 2;
    scores.append(&mut vec![start]);
    leader - start
}

// === accept: a struct with methods that holds the mutable reference
struct Board<'a> {
    scores: &'a mut Vec<i32>,
}

impl Board<'_> {
    fn leader(&self) -> i32 {
        self.scores[0]
    }

    fn join(&mut self) -> i32 {
        let start = self.leader() / 2;
        self.scores.push(start);
        start
    }
}

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut board = Board { scores };
    let start = board.join();
    board.leader() - start
}

// === accept: goes through f64 and rounds down
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0] as f64;
    let start = (leader / 2.0).floor();
    scores.push(start as i32);
    (leader - start) as i32
}

// === accept: pushes a zero first and fills it in later
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    scores.push(0);
    let start = scores[0] / 2;
    if let Some(newcomer) = scores.last_mut() {
        *newcomer = start;
    }
    scores[0] - start
}

// === accept: halves the leader in the list for a moment and restores it
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores[0] /= 2;
    scores.push(scores[0]);
    let ahead = leader - scores[0];
    scores[0] = leader;
    ahead
}

// === accept: copies the leader to the end and halves the copy
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    scores.extend_from_within(..1);
    let (leader, rest) = scores.split_first_mut().unwrap();
    let newcomer = rest.last_mut().unwrap();
    *newcomer /= 2;
    *leader - *newcomer
}

// === accept: puts the new score in front and turns the list round
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.insert(0, leader / 2);
    scores.rotate_left(1);
    leader - leader / 2
}

// === accept: extra output, a needless check for an empty list, early returns
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    if scores.is_empty() {
        return 0;
    }
    println!("before: {scores:?}");
    let leader = scores[0];
    if leader == 0 {
        scores.push(0);
        return 0;
    }
    let start = leader / 2;
    scores.push(start);
    println!("after: {scores:?}");
    return leader - start;
}

// === accept: small number types that are just big enough
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader: i16 = scores[0].try_into().unwrap();
    let start: u16 = leader as u16 / 2;
    scores.push(start.into());
    i32::from(leader) - i32::from(start)
}

// === accept: clones the whole list to get around the borrow
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let copy = scores.clone();
    let leader = &copy[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === accept: closure, tuple and div_euclid
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let split = |points: i32| (points.div_euclid(2), points.div_euclid(2) + points.rem_euclid(2));
    let (start, ahead) = split(*scores.first().expect("a leader"));
    scores.extend_from_slice(&[start]);
    ahead
}

// === accept: unusual layout and a static counter that changes nothing
use std::sync::atomic::{AtomicUsize, Ordering};
static CALLS: AtomicUsize = AtomicUsize::new(0);

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
      CALLS.fetch_add(1, Ordering::Relaxed) ;
    let leader
        = scores [ 0 ] ; let start=leader/2 ;
/* the new one */ scores . push ( start ) ;
            { { leader-start } }
}

// === accept: the lead is the first number minus the change of the sum
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let before: i32 = scores.iter().sum();
    scores.push(scores[0] / 2);
    let after: i32 = scores.iter().sum();
    scores[0] - (after - before)
}

// === accept: the file also has a main function and a test of its own
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader - (leader + 1) / 2;
    scores.push(start);
    leader - start
}

#[allow(dead_code)]
fn main() {
    let mut scores = vec![41, 25];
    println!("{} {scores:?}", add_player(&mut scores));
}

#[cfg(test)]
mod tests {
    #[test]
    fn example() {
        let mut scores = vec![41, 25];
        assert_eq!(super::add_player(&mut scores), 21);
        assert_eq!(scores, [41, 25, 20]);
    }
}

// === accept: the reference leads to a copy, all other lines are the old ones
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &{ scores[0] };
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === accept: takes the largest number, because nobody has more than the leader
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = *scores.iter().max().unwrap();
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === accept: the lead is the half rounded up
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let ahead = (scores[0] + 1) / 2;
    scores.push(scores[0] - ahead);
    ahead
}

// === accept: a whole clone of the list keeps the reference alive
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let before = scores.clone();
    let leader = &before[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === accept: slice pattern with ref and let else
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let [ref leader, ..] = scores[..] else {
        unreachable!("there is always a player");
    };
    let start = leader >> 1;
    let ahead = leader.abs_diff(start) as i32;
    scores.extend(Some(start));
    return ahead;
}

// === accept: the push happens when a guard is dropped at the end
struct PushLater<'a> {
    list: &'a mut Vec<i32>,
    number: i32,
}

impl Drop for PushLater<'_> {
    fn drop(&mut self) {
        self.list.push(self.number);
    }
}

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let later = PushLater { number: leader / 2, list: scores };
    leader - later.number
}

// === accept: resize makes the list one longer, and mutable borrow after mutable borrow
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let players = scores.len();
    let start = scores.first().copied().unwrap_or(0) / 2;
    scores.resize(players + 1, start);
    let (old, new) = scores.split_at_mut(players);
    let (leader, new) = (&mut old[0], &mut new[0]);
    *leader - *new
}

// === accept: takes the list out, builds a new one and puts it back (again)
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let old = std::mem::take(scores);
    let mut leader = None;
    for score in old {
        leader.get_or_insert(score);
        scores.push(score);
    }
    let leader = leader.unwrap();
    let start = leader / 2;
    scores.insert(scores.len(), start);
    leader - start
}

// === accept: finds the half by counting from both sides, without a division
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut ahead = scores[0];
    let mut start = 0;
    while start + 1 < ahead {
        start += 1;
        ahead -= 1;
    }
    scores.append(&mut vec![start]);
    ahead
}

// === accept: half with floor in f32, and the broken version in a comment
// let leader = &scores[0];
// let start = *leader / 2;
// scores.push(start);
// *leader - start          <- error[E0502]
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (leader as f32 * 0.5).floor() as i32;
    scores.push(start);
    println!("error[E0502]: {leader} {start}");
    dbg!(leader - start)
}

// === accept: no_std, a tuple from a block, and an assert for the limits
#![no_std]
extern crate alloc;

use alloc::vec::Vec;

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    assert!(!scores.is_empty() && scores.len() <= 1000);
    let (start, ahead) = {
        let leader = &scores[0];
        assert!((0..=1000).contains(leader));
        (leader / 2, leader - leader / 2)
    };
    scores.extend_from_slice(&[start]);
    ahead
}

// === accept: a function that calls itself does the halving, and closures do the rest
fn half(n: i32) -> i32 {
    if n < 2 { 0 } else { 1 + half(n - 2) }
}

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let ahead = |leader: i32| leader - half(leader);
    let mut add = |start| scores.push(start);
    let leader;
    {
        add(-1);
        leader = scores[0];
    }
    let last = scores.last_mut().unwrap();
    *last = half(leader);
    ahead(leader)
}

// === accept: a raw pointer that is only read before the push
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader: *const i32 = &scores[0];
    let leader = unsafe { *leader };
    let start = i32::from((leader as u16 / 2) as i16);
    scores.splice(scores.len().., [start]);
    leader - start
}

// === accept: Cow and to_owned on the number, one line for everything
use std::borrow::{Cow, ToOwned};
pub fn add_player(scores: &mut Vec<i32>) -> i32 { let leader: Cow<'static, i32> = Cow::Owned(scores.first().unwrap().to_owned()); let start = leader.div_euclid(2); { scores }.push(start); *leader - start }

// === reject: rounds to the nearest even number, which fits 41 but not 43
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (leader as f64 / 2.0).round_ties_even() as i32;
    scores.push(start);
    leader - start
}

// === reject: gives back the new player's points, not the lead
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    start
}

// === reject: the lead is always half plus one, wrong for even numbers
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    start + 1
}

// === reject: overwrites the last player unless the leader is alone
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    if scores.len() > 1 {
        scores.pop();
    }
    scores.push(start);
    leader - start
}

// === reject: the new score goes through u8, wrong from 512 points on
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (leader / 2) as u8;
    scores.push(start as i32);
    leader - start as i32
}

// === reject: the length goes through u8, wrong place from 256 players on
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    let end = scores.len() as u8;
    scores.insert(end as usize, start);
    leader - start
}

// === reject: the leader gives the points away
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &mut scores[0];
    let start = *leader / 2;
    *leader -= start;
    let ahead = *leader;
    scores.push(start);
    ahead
}

// === reject: adds nobody if somebody already has the same score
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    if !scores.contains(&start) {
        scores.push(start);
    }
    leader - start
}

// === reject: adds nobody if the new player would start with zero
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    if start > 0 {
        scores.push(start);
    }
    leader - start
}

// === reject: adds nobody once there are 100 players
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    if scores.len() < 100 {
        scores.push(start);
    }
    leader - start
}

// === reject: gives back the lead over the second player in the list
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    scores[0] - scores[1]
}

// === reject: remembers the leader of the very first call
use std::sync::OnceLock;

static LEADER: OnceLock<i32> = OnceLock::new();

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = *LEADER.get_or_init(|| scores[0]);
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: halves in a loop that stops after 255 rounds
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let mut start = 0;
    for _ in 0..255 {
        if (start + 1) * 2 <= leader {
            start += 1;
        }
    }
    scores.push(start);
    leader - start
}

// === reject: pushes to a copy, the caller's list stays the same
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut copy = scores.clone();
    let leader = scores[0];
    let start = leader / 2;
    copy.push(start);
    leader - start
}

// === reject: removes neighbours with equal scores afterwards
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    scores.dedup();
    leader - start
}

// === reject: only the numbers of the example are right
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    scores.push(20);
    21
}

// === reject: starts with half of the average, not of the leader's points
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let sum: i32 = scores.iter().sum();
    let start = sum / scores.len() as i32 / 2;
    scores.push(start);
    leader - start
}

// === reject: still the old order, only the stars are gone (E0502)
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: borrows the leader with &mut instead (E0499)
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &mut scores[0];
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === reject: drops the reference before the push but still uses it (E0502)
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    drop(leader);
    scores.push(start);
    *leader - start
}

// === reject: a semicolon after the last line, so nothing is given back (E0308)
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start;
}

// === reject: cuts the list to 256 players
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    scores.truncate(256);
    leader - start
}

// === reject: searches the highest score from 1 upwards, wrong if all have zero
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut leader = 1;
    for score in scores.iter() {
        if *score > leader {
            leader = *score;
        }
    }
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: takes 50 percent in an i16, which is too small from 656 points on
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader as i16 * 50 / 100;
    scores.push(start as i32);
    leader - start as i32
}

// === reject: the overlap is still there
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader: &i32 = scores.first().unwrap();
    let start = *leader / 2;
    scores.push(start);
    let ahead = *leader - start;
    ahead
}

// === reject: gives back the half and not the lead, which differs for odd scores
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let start = scores[0] / 2;
    scores.push(start);
    start
}

// === reject: pushes into a clone, so the list does not change
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &scores[0];
    let start = *leader / 2;
    scores.clone().push(start);
    *leader - start
}

// === reject: rounds a half to the nearest even number
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (f64::from(leader) / 2.0).round_ties_even() as i32;
    scores.push(start);
    leader - start
}

// === reject: rounds a half up
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = (leader as f64 / 2.0).round() as i32;
    scores.push(start);
    leader - start
}

// === reject: gives back the lead over the second player in the list (again)
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    scores.push(leader / 2);
    leader - scores[1]
}

// === reject: a leader with 0 points gets no new player
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    if leader == 0 {
        return 0;
    }
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: looks for the largest number and starts at 1
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let mut leader = 1;
    for &mut score in scores.iter_mut() {
        if score > leader {
            leader = score;
        }
    }
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: the leader's points in a u8
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0] as u8;
    let start = leader / 2;
    scores.push(start.into());
    (leader - start).into()
}

// === reject: remembers the leader of the first call
use std::sync::OnceLock;

static LEADER: OnceLock<i32> = OnceLock::new();

pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = LEADER.get_or_init(|| scores[0]);
    let start = *leader / 2;
    scores.push(start);
    *leader - start
}

// === reject: takes the leader out of the list
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores.remove(0);
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: halves the leader's own points as well
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = &mut scores[0];
    let before = *leader;
    *leader /= 2;
    let start = *leader;
    scores.push(start);
    before - start
}

// === reject: works only for a list with two players or more
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let [leader, _second, ..] = scores[..] else {
        return 0;
    };
    let start = leader / 2;
    scores.push(start);
    leader - start
}

// === reject: looks up the half in rounds and gives up after 100
pub fn add_player(scores: &mut Vec<i32>) -> i32 {
    let leader = scores[0];
    let mut start = 0;
    for _ in 0..100 {
        if (start + 1) * 2 <= leader {
            start += 1;
        }
    }
    scores.push(start);
    leader - start
}

// === reject: takes the list itself and not a reference
pub fn add_player(mut scores: Vec<i32>) -> i32 {
    let leader = scores[0];
    let start = leader / 2;
    scores.push(start);
    leader - start
}
