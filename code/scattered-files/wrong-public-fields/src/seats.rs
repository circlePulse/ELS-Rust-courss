pub struct Hall {
    pub rows: u32,
    pub seats_per_row: u32,
}

impl Hall {
    pub fn new(rows: u32, seats_per_row: u32) -> Self {
        Self { rows, seats_per_row }
    }

    /// The number of seats in the whole hall.
    pub fn size(&self) -> u32 {
        self.rows * self.seats_per_row
    }
}
