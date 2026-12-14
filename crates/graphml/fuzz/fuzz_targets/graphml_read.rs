//! Read both an arbitrary file and a bounded fragment inside an otherwise valid graph.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;

fn check(bytes: &[u8]) {
    match diacraft_graphml::read(bytes, 16 << 20) {
        Ok(drawing) => {
            assert!(!drawing.graphs.is_empty());
            for graph in drawing.graphs {
                for edge in graph.edges {
                    assert!(edge.source < graph.nodes.len() && edge.target < graph.nodes.len());
                    if let Some(path) = edge.appearance.path {
                        assert!(path.bends.len() <= diacraft_graphml::MAX_EDGE_POINTS);
                        assert!(path.bends.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
                    }
                }
            }
        }
        Err(error) => assert!(!error.is_empty()),
    }
}

fuzz_target!(|bytes: &[u8]| {
    check(bytes);
    let mut xml = br#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml"><graph edgedefault="directed"><node id="a"/>"#.to_vec();
    xml.extend(bytes.iter().take(4096).copied());
    xml.extend_from_slice(br#"<node id="b"/><edge source="a" target="b"/></graph></graphml>"#);
    check(&xml);
});
