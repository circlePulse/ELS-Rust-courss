pub trait Machine {
    type Product;

    fn next_product(&mut self) -> Option<Self::Product>;
}

pub struct Countdown {
    pub left: u32,
}

impl Machine for Countdown {
    type Product = u32;

    fn next_product(&mut self) -> Option<u32> {
        if self.left == 0 {
            return None;
        }
        let number = self.left;
        self.left -= 1;
        Some(number)
    }
}

pub struct Tickets {
    pub next: u32,
    pub last: u32,
}

impl Machine for Tickets {
    type Product = String;

    fn next_product(&mut self) -> Option<String> {
        if self.next >= self.last {
            return None;
        }
        let ticket = format!("ticket {}", self.next);
        self.next += 1;
        Some(ticket)
    }
}

pub fn all_products<M: Machine>(machine: &mut M) -> Vec<M::Product> {
    let mut products = Vec::new();
    while let Some(product) = machine.next_product() {
        products.push(product);
    }
    products
}
