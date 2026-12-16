use std::cell::RefCell;
use std::rc::Rc;

struct Player {
    name: String,
    team_score: Rc<RefCell<u32>>,
}

// Adds points to the player's team.
fn score(player: &Player, points: u32) {
    // TODO: Implement this function.
}

fn main() {
    let team_score = Rc::new(RefCell::new(0));

    // TODO: Fix the compiler error. Both players share the same team score.
    let ana = Player {
        name: String::from("Ana"),
        team_score: team_score,
    };
    let dan = Player {
        name: String::from("Dan"),
        team_score: team_score,
    };

    score(&ana, 3);
    score(&dan, 2);
    score(&ana, 1);

    println!("{} and {} scored {}", ana.name, dan.name, team_score.borrow());
    assert_eq!(*team_score.borrow(), 6);
    assert_eq!(Rc::strong_count(&team_score), 3);
}
