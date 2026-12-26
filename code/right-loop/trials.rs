// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: indexes everywhere
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for day in 0..levels.len() {
        if levels[day] > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for i in 0..tickets.len() {
        tickets[i].number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: counts in a variable
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    let mut number = 1;
    for ticket in tickets {
        ticket.number = number;
        number += 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: counts days in a variable
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = vec![];
    let mut day = 0;
    for &level in levels {
        if level > limit {
            days.push(day);
        }
        day += 1;
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: a pattern with &
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, &level) in levels.iter().enumerate() {
        if level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: compares references
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if level > &limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: a chain for the days
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    levels.iter().enumerate().filter(|(_, level)| **level > limit).map(|(day, _)| day).collect()
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: a chain for the names
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    tickets.into_iter().map(|ticket| ticket.name).collect()
}

// === accept: zip with the numbers
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (number, ticket) in (1..).zip(tickets) {
        ticket.number = number;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === accept: a pattern for the ticket
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::with_capacity(tickets.len());
    for Ticket { name, .. } in tickets {
        names.push(name);
    }
    names
}

// === accept: into_iter in the loop
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets.into_iter() {
        names.push(ticket.name);
    }
    names
}

// === accept: remove from the front
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(mut tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    while !tickets.is_empty() {
        names.push(tickets.remove(0).name);
    }
    names
}

// === accept: mem::take
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(mut tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in &mut tickets {
        names.push(std::mem::take(&mut ticket.name));
    }
    names
}

// === reject: days from 1
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day + 1);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: the limit counts
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level >= limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: only the first day
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
            break;
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: counts only the high days
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    let mut day = 0;
    for level in levels {
        if *level > limit {
            days.push(day);
            day += 1;
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: backwards
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate().rev() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: numbers from 0
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: adds to the old number
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number += i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: only tickets without a number
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        if ticket.number == 0 {
            ticket.number = i as u32 + 1;
        }
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: a number that is too small for 1000
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = (i as u8).wrapping_add(1) as u32;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        names.push(ticket.name);
    }
    names
}

// === reject: clones the names
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in &tickets {
        names.push(ticket.name.clone());
    }
    names
}

// === reject: pops from the end
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(mut tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    while let Some(ticket) = tickets.pop() {
        names.push(ticket.name);
    }
    names
}

// === reject: each name once
pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (day, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(day);
        }
    }
    days
}

pub fn number_tickets(tickets: &mut [Ticket]) {
    for (i, ticket) in tickets.iter_mut().enumerate() {
        ticket.number = i as u32 + 1;
    }
}

pub fn into_names(tickets: Vec<Ticket>) -> Vec<String> {
    let mut names = Vec::new();
    for ticket in tickets {
        if !names.contains(&ticket.name) {
            names.push(ticket.name);
        }
    }
    names
}
