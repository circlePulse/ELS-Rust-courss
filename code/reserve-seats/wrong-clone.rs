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
