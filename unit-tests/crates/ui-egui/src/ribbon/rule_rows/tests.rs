use super::*;

#[test]
fn the_rows_are_the_sets_that_are_not_hidden_and_a_set_with_a_rule_that_is_not_run_says_so() {
    let list = vec![
        json!({"id": 1, "name": "Flowchart Rule Set", "name_u": "Flowchart", "enabled": true, "hidden": false, "rules": [{"runs": true}, {"runs": true}]}),
        json!({"id": 2, "name": "", "name_u": "BPMN", "enabled": false, "hidden": null, "rules": [{"runs": true}, {"runs": false}]}),
        json!({"id": 3, "name": "Secret", "enabled": true, "hidden": true, "rules": []}),
        json!({"name": "no id"}),
    ];
    let rows = rows_of(&list);
    assert_eq!(
        rows,
        vec![
            SetRow { id: 1, name: "Flowchart Rule Set".to_owned(), enabled: true, partial: false },
            SetRow { id: 2, name: "BPMN".to_owned(), enabled: false, partial: true },
        ]
    );
}
