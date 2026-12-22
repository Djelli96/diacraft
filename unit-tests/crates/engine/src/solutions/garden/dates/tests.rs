use jiff::civil::date;

use super::*;

#[test]
fn a_window_in_one_month_is_one_line_and_any_other_two() {
    assert_eq!(under_plant(date(2027, 5, 8), date(2027, 5, 11), 0), "May 8\u{2013}11");
    assert_eq!(under_plant(date(2027, 4, 28), date(2027, 5, 5), 0), "Apr 28\u{2013}\nMay 5");
    assert_eq!(under_plant(date(2027, 12, 28), date(2028, 1, 4), 0), "Dec 28\u{2013}\nJan 4");
    assert_eq!(under_plant(date(2027, 5, 8), date(2028, 5, 11), 0), "May 8\u{2013}\nMay 11", "a year apart is two lines");
    assert_eq!(under_plant(date(2027, 5, 8), date(2027, 5, 8), 0), "May 8");
}

#[test]
fn the_other_languages_write_the_day_first_and_french_tells_june_from_july() {
    let french = dates::language("Français");
    assert_eq!(under_plant(date(2027, 6, 8), date(2027, 6, 11), french), "8\u{2013}11 juin");
    assert_eq!(under_plant(date(2027, 7, 8), date(2027, 7, 11), french), "8\u{2013}11 juil");
    assert_eq!(under_plant(date(2027, 5, 8), date(2027, 5, 8), french), "8 mai");
    assert_eq!(under_plant(date(2027, 4, 28), date(2027, 5, 5), dates::language("Deutsch")), "28 Apr\u{2013}\n5 Mai");
    assert_eq!(under_plant(date(2027, 3, 1), date(2027, 3, 2), dates::language("Deutsch")), "1\u{2013}2 Mär");
}
