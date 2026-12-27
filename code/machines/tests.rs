use exercise::{all_products, Countdown, Machine, Tickets};

// A product without any traits.
struct Cup {
    size: u32,
}

// A machine of the test.
struct CupMachine {
    cups: Vec<Cup>,
    calls_after_the_end: u32,
}

impl Machine for CupMachine {
    type Product = Cup;

    fn next_product(&mut self) -> Option<Cup> {
        let cup = self.cups.pop();
        if cup.is_none() {
            self.calls_after_the_end += 1;
        }
        cup
    }
}

#[test]
fn countdown_goes_down_to_1() {
    for start in [0, 1, 2, 3, 10, 300] {
        let mut countdown = Countdown { left: start };
        for number in (1..=start).rev() {
            let product: Option<u32> = countdown.next_product();
            assert_eq!(product, Some(number), "the next product of a countdown from {start}");
        }
        for _ in 0..3 {
            assert_eq!(countdown.next_product(), None, "the next product after the end of a countdown from {start}");
        }
    }
    let mut long = Countdown { left: u32::MAX };
    assert_eq!(long.next_product(), Some(u32::MAX), "the first product of the longest countdown");
    assert_eq!(long.next_product(), Some(u32::MAX - 1), "the second product of the longest countdown");
}

#[test]
fn tickets_go_up_to_the_last_one() {
    for (next, last) in [(1, 3), (7, 7), (8, 12), (0, 1), (5, 4), (9, 4), (1, 0), (98, 101)] {
        let mut tickets = Tickets { next, last };
        for number in next..=last {
            let product: Option<String> = tickets.next_product();
            assert_eq!(product, Some(format!("ticket {number}")), "the next product of the tickets {next} to {last}");
        }
        for _ in 0..3 {
            assert_eq!(tickets.next_product(), None, "the next product after the last one of the tickets {next} to {last}");
        }
    }
}

#[test]
fn all_products_collects_everything() {
    assert_eq!(all_products(&mut Countdown { left: 4 }), [4, 3, 2, 1], "all_products with a countdown from 4");
    assert_eq!(all_products(&mut Countdown { left: 0 }), [] as [u32; 0], "all_products with a countdown from 0");
    assert_eq!(all_products(&mut Tickets { next: 9, last: 11 }), ["ticket 9", "ticket 10", "ticket 11"], "all_products with the tickets 9 to 11");
}

#[test]
fn all_products_takes_what_is_left() {
    let mut countdown = Countdown { left: 5 };
    countdown.next_product();
    countdown.next_product();
    assert_eq!(all_products(&mut countdown), [3, 2, 1], "all_products with a countdown from 5, after two products");
    assert_eq!(all_products(&mut countdown), [] as [u32; 0], "all_products a second time");
}

#[test]
fn all_products_works_for_any_machine() {
    let mut machine = CupMachine { cups: vec![Cup { size: 3 }, Cup { size: 3 }, Cup { size: 1 }], calls_after_the_end: 0 };
    let mut sizes = Vec::new();
    for cup in all_products(&mut machine) {
        sizes.push(cup.size);
    }
    assert_eq!(sizes, [1, 3, 3], "all_products with a machine of the test");
    assert_eq!(machine.calls_after_the_end, 1, "how often all_products asked after the machine had returned None");
}
