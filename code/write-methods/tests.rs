mod track;
use exercise::Playlist;

fn playlist(songs: &[&str], current: usize) -> Playlist {
    Playlist { songs: songs.iter().map(|song| song.to_string()).collect(), current }
}

#[test]
fn current_song_returns_the_title() {
    let songs = ["Yesterday", "Dreams", "Africa"];
    for current in 0..3 {
        let list = playlist(&songs, current);
        let song: &str = list.current_song();
        assert_eq!(song, songs[current], "current_song of {songs:?}, when current is {current}");
        assert_eq!(list.current_song(), songs[current], "current_song called again");
        assert_eq!(list.current, current, "current after current_song");
    }
}

#[test]
fn current_song_can_be_any_title() {
    let odd = ["", " ", "Zoë", "{title}", "two\nlines", " edges ", "Dreams", "Dreams", "C:\\new"];
    for current in 0..odd.len() {
        assert_eq!(playlist(&odd, current).current_song(), odd[current], "current_song when current is {current}");
    }
}

#[test]
fn skip_goes_to_the_next_song() {
    let mut list = playlist(&["Yesterday", "Dreams", "Africa"], 0);
    let () = list.skip();
    assert_eq!(list.current, 1, "current after skip, when it was 0");
    assert_eq!(list.current_song(), "Dreams", "current_song after skip");
    list.skip();
    assert_eq!(list.current, 2, "current after a second skip");
}

#[test]
fn skip_starts_over_after_the_last_song() {
    let mut list = playlist(&["Yesterday", "Dreams", "Africa"], 2);
    list.skip();
    assert_eq!(list.current, 0, "current after skip, when the last of three songs was playing");
    let mut one = playlist(&["Yesterday"], 0);
    one.skip();
    assert_eq!(one.current, 0, "current after skip, with only one song");
}

#[test]
fn skip_goes_on_when_titles_repeat() {
    let mut list = playlist(&["Dreams", "Dreams", "Africa", "Dreams"], 0);
    for expected in [1, 2, 3, 0, 1] {
        list.skip();
        assert_eq!(list.current, expected, "current after skip, in a list with the same title several times");
    }
}

#[test]
fn skip_works_for_every_length() {
    for size in [1usize, 2, 3, 4, 10, 100, 255, 256, 257, 1000] {
        let titles: Vec<String> = (0..size).map(|n| format!("Song {n}")).collect();
        for start in [0, size / 2, size - 1] {
            let mut list = Playlist { songs: titles.clone(), current: start };
            for n in 1..=3 {
                list.skip();
                assert_eq!(list.current, (start + n) % size, "current after {n} times skip, with {size} songs, starting at {start}");
            }
            assert!(list.songs == titles, "skip should not change the songs.");
        }
    }
}

#[test]
fn into_songs_returns_all_songs() {
    let songs = ["Yesterday", "Dreams", "", "Africa", "Dreams"];
    for current in 0..songs.len() {
        assert_eq!(playlist(&songs, current).into_songs(), songs, "into_songs when current is {current}");
    }
}

#[test]
fn into_songs_moves_the_original_vec() {
    fn takes_ownership(_: fn(Playlist) -> Vec<String>) {}
    takes_ownership(Playlist::into_songs);
    let list = playlist(&["Yesterday", "Dreams"], 1);
    let vec = track::follow(&list.songs);
    let first = track::follow(&list.songs[0]);
    let songs = list.into_songs();
    assert!(vec.is(&songs), "This Vec is a copy. into_songs should return the one from the playlist.");
    assert!(first.is(&songs[0]), "The titles were copied. into_songs should return the original ones.");
}
