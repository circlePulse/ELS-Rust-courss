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
