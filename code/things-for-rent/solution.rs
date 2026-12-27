pub trait Rental {
    fn name(&self) -> String;
    fn price_per_day(&self) -> u32;

    fn deposit(&self) -> u32 {
        50
    }

    fn offer(&self, days: u32) -> String {
        let price = self.price_per_day() * (days - days / 7);
        format!("{}: {} plus {} deposit", self.name(), price, self.deposit())
    }
}

pub struct Bike {
    pub gears: u32,
}

impl Rental for Bike {
    fn name(&self) -> String {
        format!("bike with {} gears", self.gears)
    }

    fn price_per_day(&self) -> u32 {
        10 + self.gears
    }
}

pub struct Canoe {
    pub seats: u32,
}

impl Rental for Canoe {
    fn name(&self) -> String {
        format!("canoe for {}", self.seats)
    }

    fn price_per_day(&self) -> u32 {
        15 * self.seats
    }

    fn deposit(&self) -> u32 {
        200
    }
}
