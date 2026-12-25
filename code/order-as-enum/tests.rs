use exercise::Order;

fn shipped(tracking: &str) -> Order {
    Order::Shipped { tracking: tracking.to_string() }
}

#[test]
fn pay_an_open_order() {
    let order: Order = Order::Open.pay();
    assert_eq!(order, Order::Paid, "an open order after pay");
}

#[test]
fn pay_leaves_other_orders_alone() {
    assert_eq!(Order::Paid.pay(), Order::Paid, "a paid order after pay");
    assert_eq!(Order::Cancelled.pay(), Order::Cancelled, "a cancelled order after pay");
    assert_eq!(shipped("A17").pay(), shipped("A17"), "a shipped order after pay");
}

#[test]
fn ship_a_paid_order() {
    for tracking in ["A17", "", "NO 42 é", "{x}"] {
        let order: Order = Order::Paid.ship(tracking.to_string());
        assert_eq!(order, shipped(tracking), "a paid order after ship({tracking:?})");
    }
}

#[test]
fn ship_leaves_other_orders_alone() {
    assert_eq!(Order::Open.ship("B2".to_string()), Order::Open, "an open order after ship");
    assert_eq!(Order::Cancelled.ship("B2".to_string()), Order::Cancelled, "a cancelled order after ship");
    assert_eq!(shipped("A17").ship("B2".to_string()), shipped("A17"), "an order that was shipped with A17, after ship with B2");
}

#[test]
fn cancel_an_open_or_paid_order() {
    let order: Order = Order::Open.cancel();
    assert_eq!(order, Order::Cancelled, "an open order after cancel");
    assert_eq!(Order::Paid.cancel(), Order::Cancelled, "a paid order after cancel");
}

#[test]
fn cancel_leaves_other_orders_alone() {
    assert_eq!(shipped("A17").cancel(), shipped("A17"), "a shipped order after cancel");
    assert_eq!(Order::Cancelled.cancel(), Order::Cancelled, "a cancelled order after cancel");
}

#[test]
fn status_names_the_state() {
    let order = shipped("A17");
    let status: String = order.status();
    assert_eq!(status, "shipped, number A17", "the status of a shipped order");
    assert_eq!(order.status(), status, "the status when you ask for it again");
    assert_eq!(shipped("").status(), "shipped, number ", "the status of a shipped order with an empty number");
    assert_eq!(Order::Open.status(), "open", "the status of an open order");
    assert_eq!(Order::Paid.status(), "paid", "the status of a paid order");
    assert_eq!(Order::Cancelled.status(), "cancelled", "the status of a cancelled order");
}

#[test]
fn status_after_several_steps() {
    assert_eq!(Order::Open.pay().ship("A17".to_string()).cancel().status(), "shipped, number A17", "the status after pay, ship and cancel");
    assert_eq!(Order::Open.ship("A17".to_string()).pay().status(), "paid", "the status after ship and pay");
    assert_eq!(Order::Open.cancel().pay().ship("A17".to_string()).status(), "cancelled", "the status after cancel, pay and ship");
}
