// More right and wrong answers for the course check to try. Learners never see this file.

// === accept: the remainder
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current = (self.current + 1) % self.songs.len();
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: three impl blocks
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }
}

impl Playlist {
    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }
}

impl Playlist {
    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: another order
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }
}

// === accept: as_str
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        self.songs[self.current].as_str()
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: a variable for the song
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        let song = &self.songs[self.current];
        song
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: a slice of the whole title
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current][..]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: the self parameter written out
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(self: &Playlist) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(self: &mut Self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self: Self) -> Vec<String> {
        self.songs
    }
}

// === accept: if and else
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        if self.current + 1 < self.songs.len() {
            self.current += 1;
        } else {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: if as a value
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        let last = self.songs.len() - 1;
        self.current = if self.current >= last { 0 } else { self.current + 1 };
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: a helper method
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    fn is_last(&self) -> bool {
        self.current == self.songs.len() - 1
    }

    pub fn skip(&mut self) {
        if self.is_last() {
            self.current = 0;
            return;
        }
        self.current += 1;
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: a variable for the songs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        let songs = self.songs;
        songs
    }
}

// === accept: a match
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        match self.songs.get(self.current + 1) {
            Some(_) => self.current += 1,
            None => self.current = 0,
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === accept: mem::take
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(mut self) -> Vec<String> {
        std::mem::take(&mut self.songs)
    }
}

// === reject: never starts over
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: starts over one song too late
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current > self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: starts over one song too early
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() - 1 {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: stops at the last song
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current -= 1;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: starts over at the second song
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 1;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: goes back
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        if self.current == 0 {
            self.current = self.songs.len();
        }
        self.current -= 1;
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: jumps over songs with the same title
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        let old = self.current;
        self.current = (self.current + 1) % self.songs.len();
        while self.current != old && self.songs[self.current] == self.songs[old] {
            self.current = (self.current + 1) % self.songs.len();
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: always the first song
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[0]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: always the last song
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.songs.len() - 1]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: removes the song that is skipped
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.songs.remove(self.current);
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: clones the songs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(&self) -> Vec<String> {
        self.songs.clone()
    }
}

// === reject: takes ownership and clones
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs.clone()
    }
}

// === reject: collects copies of the titles
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        let mut songs = Vec::new();
        for song in &self.songs {
            songs.push(song.to_string());
        }
        songs
    }
}

// === reject: sorts the songs
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(mut self) -> Vec<String> {
        self.songs.sort();
        self.songs
    }
}

// === reject: only the songs that are left
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(mut self) -> Vec<String> {
        self.songs.split_off(self.current)
    }
}

// === reject: skip returns a new playlist
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        &self.songs[self.current]
    }

    pub fn skip(self) -> Playlist {
        let current = (self.current + 1) % self.songs.len();
        Playlist { songs: self.songs, current }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}

// === reject: trims the title
pub struct Playlist {
    pub songs: Vec<String>,
    pub current: usize,
}

impl Playlist {
    pub fn current_song(&self) -> &str {
        self.songs[self.current].trim()
    }

    pub fn skip(&mut self) {
        self.current += 1;
        if self.current == self.songs.len() {
            self.current = 0;
        }
    }

    pub fn into_songs(self) -> Vec<String> {
        self.songs
    }
}
