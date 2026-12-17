pub const MAX_PRICE: i64 = 1_000_000_000;
pub const MAX_QUANTITY: i64 = 99;
pub const MAX_LINES: usize = 10;

pub fn order_total(lines: impl IntoIterator<Item = (i64, i64)>, fee: i64) -> Option<(i64, i64)> {
    if !(0..=MAX_PRICE).contains(&fee) {
        return None;
    }
    let mut subtotal = 0_i64;
    let mut count = 0;
    for (price, quantity) in lines {
        if !(1..=MAX_PRICE).contains(&price) || !(1..=MAX_QUANTITY).contains(&quantity) {
            return None;
        }
        count += 1;
        subtotal = subtotal.checked_add(price.checked_mul(quantity)?)?;
    }
    if !(1..=MAX_LINES).contains(&count) {
        return None;
    }
    Some((subtotal, subtotal.checked_add(fee)?))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Actor {
    Buyer,
    Seller,
    Admin,
    System,
}

pub struct OrderState<'a> {
    pub status: &'a str,
    pub fulfillment: &'a str,
    pub store_active: bool,
    pub confirm_by: i64,
}

impl OrderState<'_> {
    pub fn next(&self, actor: Actor, action: &str, now: i64) -> Option<&'static str> {
        match (actor, self.status, action) {
            (Actor::Buyer, "pending", "cancel") => Some("cancelled"),
            (Actor::Seller, "pending", "accept") if self.store_active && now < self.confirm_by => {
                Some("accepted")
            }
            (Actor::Seller, "pending", "reject") => Some("rejected"),
            (Actor::System, "pending", "expire") if now >= self.confirm_by => Some("expired"),
            (Actor::Seller, "accepted", "prepare") => Some("preparing"),
            (Actor::Seller | Actor::Admin, "accepted" | "preparing", "cancel") => Some("cancelled"),
            (Actor::Seller, "preparing", "ready") if self.fulfillment == "pickup" => {
                Some("ready_for_pickup")
            }
            (Actor::Seller, "preparing", "dispatch") if self.fulfillment == "delivery" => {
                Some("out_for_delivery")
            }
            (Actor::Seller, "ready_for_pickup" | "out_for_delivery", "complete") => {
                Some("completed")
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_and_limits() {
        assert_eq!(
            order_total([(8_000, 2), (6_000, 1)], 3_000),
            Some((22_000, 25_000))
        );
        assert!(order_total([(i64::MAX, 1)], 0).is_none());
        assert!(order_total([(1, 100)], 0).is_none());
        assert!(order_total([(1, 1); 11], 0).is_none());
    }

    #[test]
    fn only_valid_transitions() {
        let order = OrderState {
            status: "pending",
            fulfillment: "pickup",
            store_active: true,
            confirm_by: 100,
        };
        assert_eq!(order.next(Actor::Seller, "accept", 99), Some("accepted"));
        assert_eq!(order.next(Actor::Seller, "accept", 100), None);
        assert_eq!(order.next(Actor::System, "expire", 100), Some("expired"));
        assert_eq!(order.next(Actor::Buyer, "complete", 99), None);
        assert_eq!(
            OrderState {
                store_active: false,
                ..order
            }
            .next(Actor::Seller, "accept", 99),
            None
        );
    }
}
