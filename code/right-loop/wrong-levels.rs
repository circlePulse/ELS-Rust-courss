pub struct Ticket {
    pub name: String,
    pub number: u32,
}

pub fn days_above(levels: &[i32], limit: i32) -> Vec<usize> {
    let mut days = Vec::new();
    for (_, level) in levels.iter().enumerate() {
        if *level > limit {
            days.push(*level as usize);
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
