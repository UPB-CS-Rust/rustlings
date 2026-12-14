use std::collections::HashMap;

// Item name -> quantity in stock
type Inventory = HashMap<String, u32>;

// Adds `amount` items to the stock (the item might be new).
fn restock(inventory: &mut Inventory, item: &str, amount: u32) {
    *inventory.entry(String::from(item)).or_insert(0) += amount;
}

// Sells one item. Returns `false` if the item doesn't exist or is out of
// stock. When the last item is sold, the entry is removed.
fn sell(inventory: &mut Inventory, item: &str) -> bool {
    let Some(quantity) = inventory.get_mut(item) else {
        return false;
    };

    *quantity -= 1;

    if *quantity == 0 {
        inventory.remove(item);
    }

    true
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shop() {
        let mut inventory = Inventory::new();
        restock(&mut inventory, "apple", 2);
        restock(&mut inventory, "pear", 1);
        restock(&mut inventory, "apple", 1);
        assert_eq!(inventory.get("apple"), Some(&3));

        assert!(sell(&mut inventory, "pear"));
        assert!(!inventory.contains_key("pear"));
        assert!(!sell(&mut inventory, "pear"));
        assert!(!sell(&mut inventory, "kiwi"));

        assert!(sell(&mut inventory, "apple"));
        assert_eq!(inventory.get("apple"), Some(&2));
    }
}
