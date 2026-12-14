use std::rc::Rc;

// A song that can be in several playlists at the same time.
struct Song {
    title: String,
}

struct Playlist {
    name: String,
    songs: Vec<Rc<Song>>,
}

fn main() {
    let song = Rc::new(Song {
        title: String::from("Bohemian Rhapsody"),
    });

    let favorites = Playlist {
        name: String::from("Favorites"),
        // Another owner, not a copy of the song.
        songs: vec![Rc::clone(&song)],
    };
    let rock = Playlist {
        name: String::from("Rock"),
        songs: vec![Rc::clone(&song)],
    };

    println!("{}: {}", favorites.name, favorites.songs[0].title);
    println!("{}: {}", rock.name, rock.songs[0].title);

    // `song`, `favorites` and `rock` own the song together.
    assert_eq!(Rc::strong_count(&song), 3);
    drop(favorites);
    assert_eq!(Rc::strong_count(&song), 2);
}
