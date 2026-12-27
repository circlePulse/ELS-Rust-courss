// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: Self and the name of the type
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Vault {
            Vault { code, tries: 3 }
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

// === accept: counts upwards
pub mod vault {
    pub struct Vault { code: u32, wrong: u8 }
    impl Vault {
        pub fn new(code: u32) -> Vault { Vault { code: code, wrong: 0 } }
        pub fn open(&mut self, code: u32) -> bool {
            if self.wrong >= 3 { false }
            else if code == self.code { self.wrong = 0; true }
            else { self.wrong += 1; false }
        }
        pub fn tries_left(&self) -> u32 { 3 - self.wrong as u32 }
    }
}

// === accept: a constant and a helper
pub mod vault {
    const TRIES: u32 = 3;
    pub struct Vault { code: u32, tries: u32 }
    impl Vault {
        fn blocked(&self) -> bool { self.tries == 0 }
        pub fn new(code: u32) -> Self { Self { code, tries: TRIES } }
        pub fn open(&mut self, code: u32) -> bool {
            if self.blocked() { return false; }
            let right = code == self.code;
            if right { self.tries = TRIES; } else { self.tries -= 1; }
            right
        }
        pub fn tries_left(&self) -> u32 { self.tries }
    }
}

// === accept: an enum for the state
pub mod vault {
    enum State { Open(u32), Blocked }
    pub struct Vault { code: u32, state: State }
    impl Vault {
        pub fn new(code: u32) -> Self { Self { code, state: State::Open(3) } }
        pub fn open(&mut self, code: u32) -> bool {
            match self.state {
                State::Blocked => false,
                State::Open(_) if code == self.code => { self.state = State::Open(3); true }
                State::Open(1) => { self.state = State::Blocked; false }
                State::Open(n) => { self.state = State::Open(n - 1); false }
            }
        }
        pub fn tries_left(&self) -> u32 { match self.state { State::Open(n) => n, State::Blocked => 0 } }
    }
}

// === accept: an Option for the code
pub mod vault {
    pub struct Vault { code: Option<u32>, tries: u32 }
    impl Vault {
        pub fn new(code: u32) -> Self { Self { code: Some(code), tries: 3 } }
        pub fn open(&mut self, code: u32) -> bool {
            if self.code == Some(code) { self.tries = 3; return true; }
            if self.tries > 0 { self.tries -= 1; }
            if self.tries == 0 { self.code = None; }
            false
        }
        pub fn tries_left(&self) -> u32 { self.tries }
    }
}

// === accept: a tuple struct
pub mod vault {
    pub struct Vault(u32, u32);
    impl Vault {
        pub fn new(code: u32) -> Self { Self(code, 3) }
        pub fn open(&mut self, code: u32) -> bool {
            if self.1 > 0 && code == self.0 { self.1 = 3; true } else { self.1 = self.1.saturating_sub(1); false }
        }
        pub fn tries_left(&self) -> u32 { self.1 }
    }
}

// === accept: a match on a tuple
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            match (self.tries, code == self.code) {
                (0, _) => false,
                (_, true) => { self.tries = 3; true }
                _ => { self.tries -= 1; false }
            }
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === accept: remembers the wrong codes
pub mod vault {
    pub struct Vault { code: u32, wrong: Vec<u32> }
    impl Vault {
        pub fn new(code: u32) -> Self { Self { code, wrong: Vec::new() } }
        pub fn open(&mut self, code: u32) -> bool {
            if self.wrong.len() == 3 { return false; }
            if code != self.code { self.wrong.push(code); return false; }
            self.wrong.clear();
            true
        }
        pub fn tries_left(&self) -> u32 { (3 - self.wrong.len()) as u32 }
    }
}

// === accept: a character that is a quote
pub mod vault {
    const QUOTE: char = '"';
    const OTHER: char = '\'';
    pub struct Sign;
    impl Sign {
        fn _is(c: char) -> bool {
            c == QUOTE || c == OTHER || c == '\\'
        }
    }

    pub struct Vault {
        code: u32,
        tries: u32,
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

// === accept: comments that mention pub
pub mod vault {
    /* pub fn code would be a mistake */
    #[derive(Debug)]
    pub struct Vault {
        // not pub: nobody should read this " one
        code: u32,
        tries: u32,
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

// === accept: two impl blocks and a private function
pub mod vault {
    pub struct Vault { code: u32, tries: u32 }
    fn same(a: u32, b: u32) -> bool { a == b }
    impl Vault { pub fn new(code: u32) -> Self { Self { code, tries: 3 } } }
    impl Vault {
        pub fn tries_left(&self) -> u32 { self.tries }
        pub fn open(&mut self, code: u32) -> bool {
            if self.tries_left() == 0 { return false }
            if same(self.code, code) { self.tries = 3; true } else { self.tries -= 1; false }
        }
    }
}

// === accept: a bool beside the number
pub mod vault {
    pub struct Vault { code: u32, tries: u32, blocked: bool }
    impl Vault {
        pub fn new(code: u32) -> Self { Self { code, tries: 3, blocked: false } }
        pub fn open(&mut self, code: u32) -> bool {
            if self.blocked { return false; }
            if code == self.code { self.tries = 3; return true; }
            self.tries -= 1;
            self.blocked = self.tries == 0;
            false
        }
        pub fn tries_left(&self) -> u32 { self.tries }
    }
}

// === reject: the number of tries is public
pub mod vault {
    pub struct Vault {
        code: u32,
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

// === reject: the code is public
pub mod vault {
    pub struct Vault {
        pub code: u32,
        tries: u32,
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

// === reject: public in the crate
pub mod vault {
    pub struct Vault {
        pub(crate) code: u32,
        tries: u32,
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

// === reject: a public tuple field
pub mod vault {
    pub struct Vault(pub u32, u32);
    impl Vault {
        pub fn new(code: u32) -> Self { Self(code, 3) }
        pub fn open(&mut self, code: u32) -> bool {
            if self.1 > 0 && code == self.0 { self.1 = 3; true } else { self.1 = self.1.saturating_sub(1); false }
        }
        pub fn tries_left(&self) -> u32 { self.1 }
    }
}

// === reject: a method that tells the code
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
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

        pub fn code(&self) -> u32 {
            self.code
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: the module is private
mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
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

// === reject: the struct is private
pub mod vault {
    struct Vault {
        code: u32,
        tries: u32,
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

// === reject: new is private
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        fn new(code: u32) -> Self {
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

// === reject: never blocks
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if code == self.code { self.tries = 3; true } else { self.tries = self.tries.saturating_sub(1); false }
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: does not give the tries back
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 { return false; }
            if code == self.code { return true; }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: blocks after two
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 2 }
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

// === reject: panics when it is blocked
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if code == self.code && self.tries > 0 { self.tries = 3; return true; }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: gives back only one try
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 { return false; }
            if code == self.code { if self.tries < 3 { self.tries += 1; } return true; }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: a wrong code when blocked frees it again
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 { self.tries = 3; return false; }
            if code == self.code { self.tries = 3; return true; }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: compares only the last digits
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Self {
            Self { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 { return false; }
            if code as u16 == self.code as u16 { self.tries = 3; return true; }
            self.tries -= 1;
            false
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === accept: pub(self) on the fields
pub mod vault {
    pub struct Vault {
        pub(self) code: u32,
        pub(self) tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Vault {
            Vault { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                true
            } else {
                self.tries -= 1;
                false
            }
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: pub(super) on a method
pub mod vault {
    pub struct Vault {
        code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Vault {
            Vault { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                true
            } else {
                self.tries -= 1;
                false
            }
        }

        pub(super) fn reset(&mut self) {
            self.tries = 3;
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}

// === reject: pub(crate) on a field
pub mod vault {
    pub struct Vault {
        pub(crate) code: u32,
        tries: u32,
    }

    impl Vault {
        pub fn new(code: u32) -> Vault {
            Vault { code, tries: 3 }
        }

        pub fn open(&mut self, code: u32) -> bool {
            if self.tries == 0 {
                return false;
            }
            if code == self.code {
                self.tries = 3;
                true
            } else {
                self.tries -= 1;
                false
            }
        }

        pub fn tries_left(&self) -> u32 {
            self.tries
        }
    }
}
