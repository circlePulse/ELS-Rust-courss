use exercise::Ticket;

fn season(owner: &str, days: u32) -> Ticket {
    Ticket::Season { owner: owner.to_string(), days }
}

#[test]
fn price_of_a_single_ticket() {
    let price: u32 = Ticket::Single.price();
    assert_eq!(price, 5, "the price of a single ticket");
}

#[test]
fn price_of_a_group() {
    for size in 1..=1000 {
        assert_eq!(Ticket::Group(size).price(), size * 4, "the price for a group of {size}");
    }
}

#[test]
fn price_of_a_season_ticket() {
    for days in 1..=1000 {
        let expected = if days < 50 { days * 2 } else { 100 };
        assert_eq!(season("Ada", days).price(), expected, "the price of a season ticket for {days} days");
    }
}

#[test]
fn label_names_the_ticket() {
    let label: String = Ticket::Single.label();
    assert_eq!(label, "Single", "the label of a single ticket");
    for size in [1, 2, 6, 255, 256, 1000] {
        assert_eq!(Ticket::Group(size).label(), format!("Group of {size}"), "the label for a group of {size}");
    }
}

#[test]
fn label_of_a_season_ticket() {
    for owner in ["Ada", "Zoë", "Ada Lovelace", "O'Neil, Bo", "{owner}", "名前"] {
        for days in [1, 7, 30, 256, 1000] {
            assert_eq!(season(owner, days).label(), format!("{owner}, {days} days"), "the label of a season ticket for {owner:?} and {days} days");
        }
    }
}

#[test]
fn price_and_label_only_read() {
    let ticket = season("Ada", 30);
    assert_eq!((ticket.price(), ticket.label(), ticket.price(), ticket.label()), (60, "Ada, 30 days".to_string(), 60, "Ada, 30 days".to_string()), "price and label, each called twice");
}

#[test]
fn extend_adds_days_to_a_season_ticket() {
    for (days, more) in [(30, 10), (1, 1), (49, 1), (30, 0), (200, 100), (1000, 1000)] {
        let mut ticket = season("Ada", days);
        let () = ticket.extend(more);
        assert_eq!(ticket.label(), format!("Ada, {} days", days + more), "the label of a season ticket for {days} days after extend({more})");
        ticket.extend(more);
        assert_eq!(ticket.label(), format!("Ada, {} days", days + more + more), "the label of a season ticket for {days} days after extend({more}) twice");
    }
}

#[test]
fn extend_leaves_other_tickets_alone() {
    let mut single = Ticket::Single;
    single.extend(10);
    assert_eq!(single.label(), "Single", "the label of a single ticket after extend(10)");
    for size in [1, 6, 1000] {
        let mut group = Ticket::Group(size);
        group.extend(10);
        assert_eq!(group.label(), format!("Group of {size}"), "the label for a group of {size} after extend(10)");
    }
}
