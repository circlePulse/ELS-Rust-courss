pub mod vault {
    pub struct Vault {
        pub code: u32,
        pub tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                return true;
            }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
