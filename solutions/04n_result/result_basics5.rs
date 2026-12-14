#[derive(Debug, PartialEq)]
enum WithdrawError {
    AccountFrozen,
    NotEnoughMoney { missing: u32 },
}

struct Account {
    balance: u32,
    frozen: bool,
}

// Withdraws `amount` from the account and returns the new balance.
// Fails if the account is frozen or if there isn't enough money (then the
// error says how much is missing).
fn withdraw(account: &mut Account, amount: u32) -> Result<u32, WithdrawError> {
    if account.frozen {
        return Err(WithdrawError::AccountFrozen);
    }

    if amount > account.balance {
        return Err(WithdrawError::NotEnoughMoney {
            missing: amount - account.balance,
        });
    }

    account.balance -= amount;
    Ok(account.balance)
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success() {
        let mut account = Account {
            balance: 100,
            frozen: false,
        };
        assert_eq!(withdraw(&mut account, 30), Ok(70));
        assert_eq!(account.balance, 70);
    }

    #[test]
    fn not_enough() {
        let mut account = Account {
            balance: 100,
            frozen: false,
        };
        assert_eq!(
            withdraw(&mut account, 130),
            Err(WithdrawError::NotEnoughMoney { missing: 30 }),
        );
        assert_eq!(account.balance, 100);
    }

    #[test]
    fn frozen() {
        let mut account = Account {
            balance: 100,
            frozen: true,
        };
        assert_eq!(withdraw(&mut account, 1), Err(WithdrawError::AccountFrozen));
    }
}
