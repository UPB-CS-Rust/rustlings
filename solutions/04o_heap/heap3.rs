struct Node {
    value: i32,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

// Creates a node without children.
fn leaf(value: i32) -> Option<Box<Node>> {
    Some(Box::new(Node {
        value,
        left: None,
        right: None,
    }))
}

// Returns the sum of all values in the tree.
fn sum(node: &Node) -> i32 {
    let mut total = node.value;
    if let Some(left) = &node.left {
        total += sum(left);
    }
    if let Some(right) = &node.right {
        total += sum(right);
    }
    total
}

// Returns the number of levels of the tree (a single node has depth 1).
fn depth(node: &Node) -> u32 {
    let left = match &node.left {
        Some(left) => depth(left),
        None => 0,
    };
    let right = match &node.right {
        Some(right) => depth(right),
        None => 0,
    };
    1 + left.max(right)
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single() {
        let root = Node {
            value: 5,
            left: None,
            right: None,
        };
        assert_eq!(sum(&root), 5);
        assert_eq!(depth(&root), 1);
    }

    #[test]
    fn tree() {
        //      1
        //     / \
        //    2   3
        //       /
        //      4
        let root = Node {
            value: 1,
            left: leaf(2),
            right: Some(Box::new(Node {
                value: 3,
                left: leaf(4),
                right: None,
            })),
        };
        assert_eq!(sum(&root), 10);
        assert_eq!(depth(&root), 3);
    }
}
