// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: every field written out
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats: seats, passengers: 0 }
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

// === accept: fields in another order
pub struct Ferry {
    pub passengers: u32,
    pub seats: u32,
    pub name: String,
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

// === accept: String::from
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: String::from(name), seats, passengers: 0 }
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

// === accept: min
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
    let boarding = people.min(free_seats(ferry));
    ferry.passengers += boarding;
    people - boarding
}

// === accept: derives traits as well
#[derive(Debug, Clone, PartialEq)]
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

// === accept: a loop that lets one after the other board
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
    let mut waiting = people;
    while waiting > 0 && ferry.passengers < ferry.seats {
        ferry.passengers += 1;
        waiting -= 1;
    }
    waiting
}

// === accept: saturating_sub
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
    let wanted = ferry.passengers + people;
    ferry.passengers = wanted.min(ferry.seats);
    wanted.saturating_sub(ferry.seats)
}

// === accept: if as a value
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
    let free = ferry.seats - ferry.passengers;
    let left = if people > free { people - free } else { 0 };
    ferry.passengers += people - left;
    left
}

// === accept: a variable for the new ferry
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    let name = String::from(name);
    let passengers = 0;
    let ferry = Ferry { name, seats, passengers };
    ferry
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

// === accept: a mutable parameter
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

pub fn board(ferry: &mut Ferry, mut people: u32) -> u32 {
    let free = free_seats(&ferry);
    if people > free {
        people = people - free;
        ferry.passengers = ferry.seats;
        people
    } else {
        ferry.passengers = ferry.passengers + people;
        0
    }
}

// === accept: methods that the functions call
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

impl Ferry {
    fn free(&self) -> u32 {
        self.seats - self.passengers
    }
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.free()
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

// === accept: destructures the ferry
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    let Ferry { seats, passengers, .. } = ferry;
    seats - passengers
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

// === reject: counts the people who boarded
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
    let boarding = people.min(free_seats(ferry));
    ferry.passengers += boarding;
    boarding
}

// === reject: returns the free seats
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
    free
}

// === reject: nobody boards if there isn't room for all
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
    people - free
}

// === reject: everybody boards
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
    ferry.passengers += people;
    0
}

// === reject: the last seat stays free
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
    let free = free_seats(ferry) + 0;
    if people < free - 1 {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats - 1;
    people - free
}

// === reject: changes the seats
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
        ferry.seats -= people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}

// === reject: starts full
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: seats }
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

// === reject: starts with one passenger
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 1 }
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

// === reject: a fixed name
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: String::from("Alma"), seats, passengers: 0 }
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

// === reject: free_seats returns the passengers
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.passengers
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

// === reject: free_seats returns all seats
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats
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

// === reject: passengers without pub
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    passengers: u32,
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

// === reject: free_seats takes the ferry
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u32,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: Ferry) -> u32 {
    ferry.seats - ferry.passengers
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = ferry.seats - ferry.passengers;
    if people <= free {
        ferry.passengers += people;
        return 0;
    }
    ferry.passengers = ferry.seats;
    people - free
}

// === reject: passengers in a u8
pub struct Ferry {
    pub name: String,
    pub seats: u32,
    pub passengers: u8,
}

pub fn new_ferry(name: &str, seats: u32) -> Ferry {
    Ferry { name: name.to_string(), seats, passengers: 0 }
}

pub fn free_seats(ferry: &Ferry) -> u32 {
    ferry.seats - ferry.passengers as u32
}

pub fn board(ferry: &mut Ferry, people: u32) -> u32 {
    let free = free_seats(ferry);
    if people <= free {
        ferry.passengers += people as u8;
        return 0;
    }
    ferry.passengers = ferry.seats as u8;
    people - free
}
