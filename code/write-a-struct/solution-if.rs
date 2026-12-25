pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}
