use super::rewrite_addresses;

#[test]
fn a_moved_notice_address_is_rewritten_and_nothing_else_changes() {
    let notice = "Portions of this software are derived from third-party works:\n\
                      * musl libc https://www.musl-libc.org/. This library contains the following\n\
                      * The CORE-MATH project https://core-math.gitlabpages.inria.fr/.\n";
    let expected = "Portions of this software are derived from third-party works:\n\
                        * musl libc https://musl.libc.org/. This library contains the following\n\
                        * The CORE-MATH project https://core-math.gitlabpages.inria.fr/.\n";
    assert_eq!(rewrite_addresses(notice), expected);
    assert_eq!(rewrite_addresses("A notice without an address."), "A notice without an address.");
}
