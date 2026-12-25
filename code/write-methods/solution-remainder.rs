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
