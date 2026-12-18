use super::*;

fn card(name: &str) -> Vec<String> {
    words(&Imported { name: name.to_owned(), notes: Vec::new(), routed: 0, left_unrouted: 0 })
}

#[test]
fn the_import_card_of_dot_and_graphml_says_the_file_stays_as_it_is() {
    let read_only = card("a.bpmn")[0].clone();
    for name in ["graph.dot", "graph.gv", "graph.graphml", "graph.GRAPHML"] {
        let said = card(name);
        assert_eq!(said.len(), 1, "{name}: {said:?}");
        assert_eq!(said[0], read_only.replace("a.bpmn", name), "{name}");
        assert!(!said[0].contains("replaces"), "{name}: {}", said[0]);
    }
}
