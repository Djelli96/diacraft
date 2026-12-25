//! A decimal number as a file writes it, multiplied by a ratio of two whole numbers with no loss, and the shortest one that gives a number back.

/// The most digits of a number that count: more than the 17 that tell a double from the next one, and few enough that a product with a whole number of a scale fits.
const DIGITS: u32 = 24;

/// From here on, and below one in this many, a number is written with an exponent: as a plain decimal, a few characters of a path (`1e300`) would be hundreds.
const PLAIN: i32 = 40;

/// `digits` times ten to the power of minus `places`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Decimal {
    negative: bool,
    digits: u128,
    places: i32,
}

impl Decimal {
    /// The number `text` as SVG writes one: a sign, digits with a point, an exponent. `None` for anything else.
    pub(super) fn read(text: &str) -> Option<Decimal> {
        let body = text.strip_prefix(['-', '+']).unwrap_or(text);
        let (mantissa, exponent) = match body.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, exponent.parse::<i32>().ok()?),
            None => (body, 0),
        };
        let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
        if whole.is_empty() && fraction.is_empty() {
            return None;
        }
        let (mut digits, mut places, mut kept) = (0u128, 0i32, 0u32);
        for (at, byte) in whole.bytes().chain(fraction.bytes()).enumerate() {
            let digit = byte.checked_sub(b'0').filter(|digit| *digit < 10)?;
            let of_fraction = at >= whole.len();
            if kept < DIGITS {
                digits = digits.checked_mul(10)?.checked_add(u128::from(digit))?;
                places = places.checked_add(i32::from(of_fraction))?;
                kept = kept.saturating_add(u32::from(digits != 0));
            } else if !of_fraction {
                places = places.checked_sub(1)?;
            }
        }
        Some(Decimal { negative: text.starts_with('-'), digits, places: places.checked_sub(exponent)? })
    }

    pub(super) fn is_zero(self) -> bool {
        self.digits == 0
    }

    /// The double nearest to the number times `by` over `over`. `None` past the doubles.
    pub(super) fn times(self, by: u32, over: u32) -> Option<f64> {
        let (digits, places, exact) = self.product(by, over)?;
        // What the division left makes the number a little more than its digits say.
        let (more, places) = if exact { ("", places) } else { ("1", places.checked_add(1)?) };
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}{digits}{more}e{}", places.checked_neg()?).parse::<f64>().ok().filter(|n| n.is_finite())
    }

    /// The digits and the places of the number times `by` over `over`, to 27 digits or more, and whether that is all of it.
    fn product(self, by: u32, over: u32) -> Option<(u128, i32, bool)> {
        let over = u128::from(over);
        let (mut digits, mut places) = (self.digits.checked_mul(u128::from(by))?, self.places);
        while let Some(tenfold) = digits.checked_mul(10).filter(|_| digits != 0) {
            (digits, places) = (tenfold, places.checked_add(1)?);
        }
        Some((digits.checked_div(over)?, places, digits.checked_rem(over)? == 0))
    }

    /// The number of the fewest digits that [`Decimal::times`] makes `value`.
    pub(super) fn that_makes(value: f64, by: u32, over: u32) -> Option<Decimal> {
        let whole = Decimal::read(&format!("{value:.23e}"))?;
        let (digits, places, _) = whole.product(over, by)?;
        let count = digits.checked_ilog10()?.checked_add(1)?;
        (1..=count.min(DIGITS)).find_map(|kept| {
            let left_out = count.checked_sub(kept)?;
            let unit = 10u128.checked_pow(left_out)?;
            let digits = digits.checked_add(unit / 2)?.checked_div(unit)?;
            let rounded = Decimal { negative: whole.negative, digits, places: places.checked_sub(i32::try_from(left_out).ok()?)? };
            (rounded.times(by, over) == Some(value)).then_some(rounded)
        })
    }

    /// The number as text: a plain decimal, with no zero that says nothing.
    pub(super) fn text(self) -> String {
        let (mut digits, mut places) = (self.digits, self.places);
        while places > 0 && digits != 0 && digits.is_multiple_of(10) {
            (digits, places) = (digits / 10, places.saturating_sub(1));
        }
        let sign = if self.negative { "-" } else { "" };
        if !(-PLAIN..=PLAIN).contains(&places) {
            return format!("{sign}{digits}e{}", places.saturating_neg());
        }
        let Ok(after) = usize::try_from(places) else {
            return format!("{sign}{digits}{}", "0".repeat(usize::try_from(places.unsigned_abs()).unwrap_or_default()));
        };
        let padded = format!("{digits:0>width$}", width = after.saturating_add(1));
        let (whole, fraction) = padded.split_at(padded.len().saturating_sub(after));
        if fraction.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{fraction}") }
    }
}

/// `value` as text, in the fewest digits that give it back.
pub(super) fn shown(value: f64) -> String {
    let size = value.abs();
    if size != 0.0 && !(1e-30..1e30).contains(&size) { format!("{value:e}") } else { format!("{value}") }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/decimal/tests.rs"]
mod tests;
