use std::rc::Rc;

// A song that can be in several playlists at the same time.
struct Song {
    title: String,
}

struct Playlist {
    name: String,
    // TODO: Change the type so that several playlists can own the same song.
    songs: Vec<Song>,
}

fn main() {
    // TODO: Fix the compiler errors.
    let song = Song {
        title: String::from("Bohemian Rhapsody"),
    };

    let favorites = Playlist {
        name: String::from("Favorites"),
        songs: vec![song],
    };
    let rock = Playlist {
        name: String::from("Rock"),
        songs: vec![song],
    };

    println!("{}: {}", favorites.name, favorites.songs[0].title);
    println!("{}: {}", rock.name, rock.songs[0].title);

    // `song`, `favorites` and `rock` own the song together.
    assert_eq!(Rc::strong_count(&song), 3);
    drop(favorites);
    assert_eq!(Rc::strong_count(&song), 2);
}
