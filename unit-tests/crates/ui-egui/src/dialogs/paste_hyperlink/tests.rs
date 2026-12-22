use super::*;

#[test]
fn a_file_name_is_what_follows_the_last_separator() {
    assert_eq!(file_name("/home/a/plan.diacraft"), "plan.diacraft");
    assert_eq!(file_name(r"C:\Users\a\plan.diacraft"), "plan.diacraft");
    assert_eq!(file_name("plan.diacraft"), "plan.diacraft");
    assert_eq!(file_name("/home/a/"), "/home/a/", "a path that ends in a separator is shown whole");
    assert_eq!(file_name(""), "");
}
