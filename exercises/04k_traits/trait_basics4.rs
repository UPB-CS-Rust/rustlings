struct Ticket {
    id: u32,
    owner: String,
}

trait Redeem {
    // TODO: Fix the compiler error. The method should consume the ticket.
    fn redeem(&self) -> String;
}

impl Redeem for Ticket {
    fn redeem(&self) -> String {
        println!("Ticket {} redeemed", self.id);
        self.owner
    }
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redeem_ticket() {
        let ticket = Ticket {
            id: 7,
            owner: String::from("Ana"),
        };
        let owner = ticket.redeem();
        assert_eq!(owner, "Ana");
    }
}
