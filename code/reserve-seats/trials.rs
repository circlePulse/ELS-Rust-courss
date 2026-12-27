// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: get_mut and let else
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    let Some(place) = seats.get_mut(seat) else {
        return Err(SeatError::NoSuchSeat);
    };
    match place {
        Some(owner) => Err(SeatError::Taken(owner.clone())),
        None => {
            *place = Some(name.to_string());
            Ok(())
        }
    }
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    let Some(place) = seats.get_mut(seat) else {
        return Err(SeatError::NoSuchSeat);
    };
    let Some(name) = place.take() else {
        return Err(SeatError::NotTaken);
    };
    Ok(name)
}

// === accept: ok_or and ? twice
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    let place = seats.get_mut(seat).ok_or(SeatError::NoSuchSeat)?;
    let name = place.take().ok_or(SeatError::NotTaken)?;
    Ok(name)
}

// === accept: a match on get
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    match seats.get(seat) {
        None => Err(SeatError::NoSuchSeat),
        Some(Some(owner)) => Err(SeatError::Taken(owner.to_string())),
        Some(None) => {
            seats[seat] = Some(String::from(name));
            Ok(())
        }
    }
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === accept: the variants in another order
#[derive(PartialEq, Eq, Clone, Debug)]
pub enum SeatError {
    NotTaken,
    NoSuchSeat,
    Taken(String),
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === accept: is_some and clone
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat < seats.len() {
        if seats[seat].is_some() {
            let owner = seats[seat].clone().unwrap();
            return Err(SeatError::Taken(owner));
        }
        seats[seat] = Some(name.to_string());
        return Ok(());
    }
    Err(SeatError::NoSuchSeat)
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === accept: clone, then None
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    let result = match &seats[seat] {
        Some(name) => Ok(name.clone()),
        None => Err(SeatError::NotTaken),
    };
    seats[seat] = None;
    result
}

// === accept: a loop for the seat
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    for (i, place) in seats.iter_mut().enumerate() {
        if i == seat {
            return match place.take() {
                Some(name) => Ok(name),
                None => Err(SeatError::NotTaken),
            };
        }
    }
    Err(SeatError::NoSuchSeat)
}

// === accept: a function for the place
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

fn place(seats: &mut [Option<String>], seat: usize) -> Result<&mut Option<String>, SeatError> {
    seats.get_mut(seat).ok_or(SeatError::NoSuchSeat)
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    let place = place(seats, seat)?;
    if let Some(owner) = place {
        return Err(SeatError::Taken(owner.clone()));
    }
    *place = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    place(seats, seat)?.take().ok_or(SeatError::NotTaken)
}

// === accept: mem::replace
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    match std::mem::replace(&mut seats[seat], None) {
        Some(name) => Ok(name),
        None => Err(SeatError::NotTaken),
    }
}

// === accept: map_or
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    seats.get_mut(seat).map_or(Err(SeatError::NoSuchSeat), |place| place.take().ok_or(SeatError::NotTaken))
}

// === reject: seats from 1
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if seat == 0 {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: one seat too many
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat > seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: the new name in the error
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(name.to_string() + &owner[owner.len()..]));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: the owner may reserve again
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        if owner == name {
            return Ok(());
        }
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: replaces the owner
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    match seats[seat].replace(name.to_string()) {
        Some(owner) => Err(SeatError::Taken(owner)),
        None => Ok(()),
    }
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: an empty name means free
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] && !owner.is_empty() {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: the seat stays taken
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].clone().ok_or(SeatError::NotTaken)
}

// === reject: a free seat doesn't exist
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NoSuchSeat)
}

// === reject: an empty name for a free seat
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    Ok(seats[seat].take().unwrap_or(String::new()))
}

// === reject: cancel panics without the seat
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: reserves the next free seat
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        let error = Err(SeatError::Taken(owner.clone()));
        if seat + 1 < seats.len() && seats[seat + 1].is_none() {
            seats[seat + 1] = Some(name.to_string());
        }
        return error;
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: without PartialEq
#[derive(Debug)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    seats[seat].take().ok_or(SeatError::NotTaken)
}

// === reject: cancels all seats of the owner
#[derive(Debug, PartialEq)]
pub enum SeatError {
    NoSuchSeat,
    Taken(String),
    NotTaken,
}

pub fn reserve(seats: &mut [Option<String>], seat: usize, name: &str) -> Result<(), SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    if let Some(owner) = &seats[seat] {
        return Err(SeatError::Taken(owner.clone()));
    }
    seats[seat] = Some(name.to_string());
    Ok(())
}

pub fn cancel(seats: &mut [Option<String>], seat: usize) -> Result<String, SeatError> {
    if seat >= seats.len() {
        return Err(SeatError::NoSuchSeat);
    }
    let owner = seats[seat].take().ok_or(SeatError::NotTaken)?;
    for other in seats {
        if *other == Some(owner.clone()) {
            *other = None;
        }
    }
    Ok(owner)
}
