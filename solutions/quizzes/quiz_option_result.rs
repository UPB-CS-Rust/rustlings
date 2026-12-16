// This quiz tests:
// - Traits and generics
// - Option
// - Result
//
// A shop sells items with prices in cents. Implement:
//
// - The trait `Priced` for `Item` (the price of an item) and for `Bundle`
//   (the sum of the prices of its items minus its discount in percent,
//   rounded down).
// - `cheapest`: Returns the index of the cheapest element of any slice of
//   `Priced` values, or `None` for an empty slice (first one on ties).
// - `parse_item`: Parses a line like "apple:250" into an `Item`.
//   Errors: `ParseError::MissingColon`, `ParseError::EmptyName` and
//   `ParseError::BadPrice` (the price isn't a number).

#[derive(Debug, PartialEq)]
struct Item {
    name: String,
    price: u32,
}

struct Bundle {
    items: [Item; 2],
    discount_percent: u32,
}

#[derive(Debug, PartialEq)]
enum ParseError {
    MissingColon,
    EmptyName,
    BadPrice,
}

trait Priced {
    fn price(&self) -> u32;
}

impl Priced for Item {
    fn price(&self) -> u32 {
        self.price
    }
}

impl Priced for Bundle {
    fn price(&self) -> u32 {
        let mut sum = 0;
        for item in &self.items {
            sum += item.price();
        }
        sum * (100 - self.discount_percent) / 100
    }
}

fn cheapest<T: Priced>(items: &[T]) -> Option<usize> {
    let mut best: Option<usize> = None;

    for (i, item) in items.iter().enumerate() {
        match best {
            Some(b) if items[b].price() <= item.price() => {}
            _ => best = Some(i),
        }
    }

    best
}

fn parse_item(line: &str) -> Result<Item, ParseError> {
    let (name, price) = line.split_once(':').ok_or(ParseError::MissingColon)?;

    if name.is_empty() {
        return Err(ParseError::EmptyName);
    }

    let price = price.parse::<u32>().ok().ok_or(ParseError::BadPrice)?;

    Ok(Item {
        name: String::from(name),
        price,
    })
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, price: u32) -> Item {
        Item {
            name: String::from(name),
            price,
        }
    }

    #[test]
    fn prices() {
        assert_eq!(item("apple", 250).price(), 250);
        let bundle = Bundle {
            items: [item("a", 100), item("b", 99)],
            discount_percent: 10,
        };
        assert_eq!(bundle.price(), 179);
    }

    #[test]
    fn find_cheapest() {
        let items = [item("a", 5), item("b", 3), item("c", 3)];
        assert_eq!(cheapest(&items), Some(1));
        let empty: [Item; 0] = [];
        assert_eq!(cheapest(&empty), None);
    }

    #[test]
    fn parsing() {
        assert_eq!(parse_item("apple:250"), Ok(item("apple", 250)));
        assert_eq!(parse_item("apple 250"), Err(ParseError::MissingColon));
        assert_eq!(parse_item(":250"), Err(ParseError::EmptyName));
        assert_eq!(parse_item("apple:cheap"), Err(ParseError::BadPrice));
    }
}
