use super::*;

fn claims(list: &[(usize, u32)]) -> (HashMap<usize, u32>, HashSet<u32>) {
    let mut claimed: HashSet<u32> = HashSet::from([0]);
    let wanted = list.iter().copied().filter(|(at, id)| *at != 0 && claimed.insert(*id)).collect();
    (wanted, claimed)
}

/// A style that claims none keeps its place's number when it is free, one that claims takes its claim, and the root is 0: the task's numbering 0, 1, 2, 6, 7, 30 as entries say it.
#[test]
fn a_style_keeps_its_places_number_or_takes_its_claim() {
    let (wanted, claimed) = claims(&[(3, 6), (4, 7), (5, 30)]);
    assert_eq!(number(6, &wanted, &claimed), Some(vec![0, 1, 2, 6, 7, 30]));
    let (wanted, claimed) = claims(&[]);
    assert_eq!(number(4, &wanted, &claimed), Some(vec![0, 1, 2, 3]));
    assert_eq!(number(0, &wanted, &claimed), Some(Vec::new()));
}

/// A style that claims none and whose place another style holds is numbered past every claim and every place, in the order of the places.
#[test]
fn a_style_whose_place_is_held_takes_the_next_number_past_everything() {
    let (wanted, claimed) = claims(&[(1, 5), (2, 4)]);
    // Places 0 to 5: 0, 5, 4, then place 3 (free), place 4 (held by a claim) and place 5 (held by a claim): 6 and 7 (past the claim 5 and the 6 places).
    assert_eq!(number(6, &wanted, &claimed), Some(vec![0, 5, 4, 3, 6, 7]));
    // The claim 4,000,000,000 and many unclaimed places that it does not hold: nothing is counted to it.
    let (wanted, claimed) = claims(&[(1, 4_000_000_000)]);
    assert_eq!(number(3, &wanted, &claimed), Some(vec![0, 4_000_000_000, 2]));
    // A claim of the greatest number leaves none past it: the styles that need one take the least numbers from the count of style sheets up that no claim holds.
    let (wanted, claimed) = claims(&[(1, u32::MAX), (4, 2), (5, 3)]);
    assert_eq!(number(6, &wanted, &claimed), Some(vec![0, u32::MAX, 6, 7, 2, 3]), "places 2 and 3 are held by the claims of two others");
}

/// Whatever is claimed (a sweep of claims over six places, some of them held twice or naming the root's 0), no two style sheets hold one `ID` and the root holds 0.
#[test]
fn no_two_styles_hold_one_id_whatever_is_claimed() {
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..2_000 {
        let count = 1 + usize::try_from(next() % 12).unwrap_or(0);
        let list: Vec<(usize, u32)> = (0..usize::try_from(next() % 10).unwrap_or(0))
            .map(|_| (usize::try_from(next() % 14).unwrap_or(0) % count, u32::try_from(next() % 20).unwrap_or(0)))
            .collect();
        // A claim for a place that holds one already is the entry loop's to ignore: the first stands.
        let mut seen: HashSet<usize> = HashSet::new();
        let list: Vec<(usize, u32)> = list.into_iter().filter(|(at, _)| seen.insert(*at)).collect();
        let (wanted, claimed) = claims(&list);
        let ids = number(count, &wanted, &claimed).unwrap();
        let held: HashSet<u32> = ids.iter().copied().collect();
        assert_eq!(held.len(), ids.len(), "{count} styles, claims {list:?}: {ids:?}");
        assert_eq!(ids.first(), Some(&0), "{ids:?}");
    }
}

/// A link that names a place of the file names the `ID` of the style there, a link that names none is left as it is, and no link stays no link.
#[test]
fn a_link_is_put_through_the_map_and_a_number_that_is_no_place_is_left() {
    let ids = [0, 1, 2, 6, 7, 30];
    let links = Links { line: Some(3), fill: Some(5), text: None };
    assert_eq!(map_links(links, &ids), Links { line: Some(6), fill: Some(30), text: None });
    let outside = Links { line: Some(6), fill: Some(u32::MAX), text: Some(0) };
    assert_eq!(map_links(outside, &ids), outside, "6 is no place of six style sheets, and nor is the greatest number; the root stays 0");
    assert_eq!(map_links(Links::default(), &ids), Links::default());
    assert_eq!(map_links(links, &[]), links);
}
