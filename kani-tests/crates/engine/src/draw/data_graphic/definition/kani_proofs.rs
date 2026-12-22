
use super::{
    ColoringMethod, Definition, ICON_STYLES, Item, ItemType, Operand, OperandKind, Operator, Position, RULES, Rule, initial_rules, rule_rows,
};

macro_rules! a_move_among {
    ($name:ident, $n:literal, $unwind:literal) => {
        #[kani::proof]
        #[kani::unwind($unwind)]
        fn $name() {
            let mut kinds = [ItemType::Text; $n];
            let mut at = 0;
            while at < $n {
                kinds[at] = any_kind();
                at += 1;
            }
            let draws = |at: usize| at < $n && kinds[at] != ItemType::ColorByValue;
            let settled = colours_first(kinds.iter().copied());
            let unmoved = moved::<$n>(0, 0);
            // Every place of the list, the place after it and the last `usize`.
            let mut places = [usize::MAX; $n + 2];
            let mut at = 0;
            while at <= $n {
                places[at] = at;
                at += 1;
            }
            let mut moved_unsettled = false;
            for from in places {
                for to in places {
                    let mut list = listing(&kinds);
                    let made = list.move_item(from, to);
                    assert_eq!(made, (from != to) & draws(from) & draws(to));
                    holds(&list, &kinds, &if made { moved::<$n>(from, to) } else { unmoved });
                    if settled {
                        assert!(colours_first(list.items.iter().map(|item| item.kind)));
                    }
                    kani::cover!(made & (from > to), "a move up");
                    kani::cover!(made & (from < to), "a move down");
                    kani::cover!(!made & settled & (from < $n) & (to < $n) & (from != to), "a move of a colour item, or to the place of one");
                    kani::cover!(!made & (from == usize::MAX), "a place far past the list");
                    moved_unsettled |= made & !settled;
                    std::mem::forget(list);
                }
            }
            // Two items cannot hold a colour item after one that draws and still move.
            if $n >= 3 {
                kani::cover!(moved_unsettled, "a move in a list with a colour item after one that draws");
            }
        }
    };
}

a_move_among!(a_move_among_2_items_is_the_move_of_one_that_draws_among_those_that_draw, 2, 6);
a_move_among!(a_move_among_3_items_is_the_move_of_one_that_draws_among_those_that_draw, 3, 7);

/// Any of the four item types.
fn any_kind() -> ItemType {
    let pick: u8 = kani::any();
    kani::assume(pick < 4);
    ItemType::ALL[usize::from(pick)]
}

/// An item of `kind` numbered `number` that holds no text and no list.
fn bare(kind: ItemType, number: u32) -> Item {
    Item {
        kind,
        field: String::new(),
        style: String::new(),
        details: Vec::new(),
        rules: Vec::new(),
        coloring: ColoringMethod::Unique,
        assignments: Vec::new(),
        other_assignments: Vec::new(),
        use_default_position: true,
        position: Position::default(),
        tag: String::new(),
        number,
    }
}

/// A definition of the items of `kinds`, numbered 1 up in their order.
fn listing<const N: usize>(kinds: &[ItemType; N]) -> Definition {
    let mut list = Definition::new("");
    list.items = Vec::with_capacity(N);
    let mut at = 0;
    while at < N {
        list.items.push(bare(kinds[at], at as u32 + 1));
        at += 1;
    }
    list
}

/// Whether no Color by Value item stands after an item that draws, in a list of items of the types `kinds`.
fn colours_first(kinds: impl Iterator<Item = ItemType>) -> bool {
    let mut seen_drawn = false;
    for kind in kinds {
        if kind != ItemType::ColorByValue {
            seen_drawn = true;
        } else if seen_drawn {
            return false;
        }
    }
    true
}

/// The numbers of a list of `N` items numbered 1 up after the item at `from` is moved to `to`.
fn moved<const N: usize>(from: usize, to: usize) -> [u32; N] {
    let mut order = [0_u32; N];
    let mut at = 0;
    while at < N {
        order[at] = at as u32 + 1;
        at += 1;
    }
    let item = order[from];
    let mut at = from;
    while at < to {
        order[at] = order[at + 1];
        at += 1;
    }
    while at > to {
        order[at] = order[at - 1];
        at -= 1;
    }
    order[to] = item;
    order
}

/// The items of `list` are those of `kinds`, numbered 1 up, in the order `order`.
fn holds<const N: usize>(list: &Definition, kinds: &[ItemType; N], order: &[u32; N]) {
    assert_eq!(list.items.len(), N);
    let mut at = 0;
    while at < N {
        let number = order[at];
        assert_eq!(list.items[at].number, number);
        assert!(list.items[at].kind == kinds[number as usize - 1]);
        at += 1;
    }
}

#[kani::proof]
#[kani::unwind(12)]
fn an_icon_set_uses_two_to_five_rules_and_starts_them_as_equals() {
    const OTHERS: [&str; 3] = ["", "icon set 1", "Icon set 5"];
    let pick: usize = kani::any();
    kani::assume(pick < ICON_STYLES.len() + OTHERS.len());
    let style = if pick < ICON_STYLES.len() { ICON_STYLES[pick] } else { OTHERS[pick - ICON_STYLES.len()] };
    let rows = rule_rows(style);
    assert!((2..=RULES).contains(&rows));
    let rules = initial_rules(style);
    assert_eq!(rules.len(), RULES);
    let mut at = 0;
    while at < RULES {
        let rule = &rules[at];
        assert!(rule.operator == if at < rows { Operator::Equals } else { Operator::NotUsed });
        assert!(rule.first.is_none() & rule.second.is_none());
        assert!(!rule.is_used());
        at += 1;
    }
    std::mem::forget(rules);
    kani::cover!(rows == 2, "two rules");
    kani::cover!(rows == 3, "three rules");
    kani::cover!(rows == 4, "four rules");
    kani::cover!((rows == RULES) & (pick < ICON_STYLES.len()), "a set of five");
    kani::cover!((rows == RULES) & (pick >= ICON_STYLES.len()), "a name that is no set");
}

/// No operand, or one of any kind with no text.
fn any_operand() -> Option<Operand> {
    let pick: u8 = kani::any();
    kani::assume(pick <= 4);
    OperandKind::ALL.get(usize::from(pick)).map(|kind| Operand { kind: *kind, text: String::new() })
}

#[kani::proof]
fn a_rule_is_used_when_it_compares_and_has_an_operand() {
    let pick: usize = kani::any();
    kani::assume(pick < Operator::ALL.len());
    let operator = Operator::ALL[pick];
    let rule = Rule { operator, first: any_operand(), second: any_operand() };
    let given = rule.first.is_some() | rule.second.is_some();
    assert_eq!(rule.is_used(), (operator != Operator::NotUsed) & given);
    kani::cover!(rule.is_used() & rule.first.is_none(), "used by its second operand alone");
    kani::cover!(!rule.is_used() & given, "an operand but not used");
    std::mem::forget(rule);
}
