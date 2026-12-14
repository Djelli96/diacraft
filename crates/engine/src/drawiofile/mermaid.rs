//! A bounded adapter for a small subset of the public Mermaid flowchart grammar.
//! See https://mermaid.js.org/syntax/flowchart.html. The adapter emits our own simple graph,
//! reusing the normal diagram reader for editable nodes, glued connectors and document limits.

use std::collections::BTreeMap;
use std::path::Path;

const MAX_BYTES: usize = 128 * 1024;
const MAX_NODES: usize = 64;
const MAX_LINKS: usize = 128;
const MAX_LABEL_BYTES: usize = 256;

/// A Mermaid suffix selects the parser only when the bytes do not identify an existing format.
pub(crate) fn file_is_mermaid(path: &str, bytes: &[u8]) -> bool {
    let named = Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mmd") || ext.eq_ignore_ascii_case("mermaid"));
    named
        && !bytes.starts_with(b"PK")
        && diacraft_mxfile::sniff(bytes).is_none()
        && !crate::svgfile::is_ours(bytes)
        && diacraft_scenejson::sniff(bytes).is_none()
}

struct Node {
    index: usize,
    text: String,
    diamond: bool,
}

/// One statement per line. Unknown syntax is refused rather than silently dropping a node.
pub(crate) fn graph(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_BYTES {
        return Err("the Mermaid source is larger than 128 KiB".to_owned());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the Mermaid source is not UTF-8".to_owned())?;
    let mut lines = text.trim_start_matches('\u{feff}').lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim().trim_end_matches(';').trim_end();
        if line.starts_with("%%{") {
            return Some(Err(format!("Mermaid line {}: directives are not supported", i + 1)));
        }
        (!line.is_empty() && !line.starts_with("%%")).then_some(Ok((i + 1, line)))
    });
    let Some((_, header)) = lines.next().transpose()? else {
        return Err("the Mermaid source is empty".to_owned());
    };
    let mut header = header.split_ascii_whitespace();
    if !matches!(header.next(), Some("flowchart" | "graph")) {
        return Err("only Mermaid flowcharts are supported".to_owned());
    }
    let direction = header.next().unwrap_or("TD");
    if !matches!(direction, "TB" | "TD" | "BT" | "LR" | "RL") || header.next().is_some() {
        return Err("the Mermaid flowchart needs direction TB, TD, BT, LR or RL".to_owned());
    }

    let mut nodes = BTreeMap::new();
    let mut edges = Vec::new();
    for entry in lines {
        let (number, line) = entry?;
        let error = |words| format!("Mermaid line {number}: {words}");
        if let Some((left, right)) = split_arrow(line) {
            if edges.len() == MAX_LINKS {
                return Err(error("the flowchart has more than 128 arrows"));
            }
            let (label, right) = if let Some(label_and_node) = right.trim_start().strip_prefix('|') {
                label_and_node.split_once('|').ok_or_else(|| error("the arrow label needs a closing |"))?
            } else {
                ("", right)
            };
            let label = decode_label(label).map_err(error)?;
            let from = node(left, &mut nodes).map_err(error)?;
            let to = node(right, &mut nodes).map_err(error)?;
            edges.push((from, to, label));
        } else {
            node(line, &mut nodes).map_err(error)?;
        }
    }
    if nodes.is_empty() {
        return Err("the Mermaid flowchart has no nodes".to_owned());
    }
    Ok(emit(direction, nodes, &edges))
}

/// Only an arrow outside the node's label connects two nodes.
fn split_arrow(line: &str) -> Option<(&str, &str)> {
    let mut closing = None;
    let mut quoted = false;
    for (at, ch) in line.char_indices() {
        match ch {
            '"' if closing.is_some() => quoted = !quoted,
            _ if quoted => {}
            '[' | '{' if closing.is_none() => closing = Some(if ch == '[' { ']' } else { '}' }),
            _ if closing == Some(ch) => closing = None,
            '-' if closing.is_none() => {
                if let Some(right) = line.get(at..)?.strip_prefix("-->") {
                    return Some((line.get(..at)?, right));
                }
            }
            _ => {}
        }
    }
    None
}

fn node<'a>(input: &'a str, nodes: &mut BTreeMap<&'a str, Node>) -> Result<usize, &'static str> {
    let input = input.trim();
    let end = input.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(input.len());
    let id = input.get(..end).unwrap_or_default();
    if id.is_empty() || id.len() > 64 || id == "end" {
        return Err("use a node ID of up to 64 ASCII letters, digits or underscores");
    }
    let rest = input.get(end..).unwrap_or_default().trim();
    let (label, diamond) = if rest.is_empty() {
        (None, false)
    } else {
        let (raw, diamond) = if let Some(raw) = rest.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            (raw, false)
        } else if let Some(raw) = rest.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            (raw, true)
        } else {
            return Err("expected a node ID, ID[label], ID{label}, or one --> arrow per line");
        };
        if !raw.starts_with('"') && raw.contains(['[', ']', '{', '}']) {
            return Err("nested node delimiters are not supported");
        }
        (Some(decode_label(raw)?), diamond)
    };
    let index = nodes.len();
    if let Some(known) = nodes.get_mut(id) {
        if let Some(label) = label {
            known.text = label;
            known.diamond = diamond;
        }
        return Ok(known.index);
    }
    if index == MAX_NODES {
        return Err("the flowchart has more than 64 nodes");
    }
    nodes.insert(id, Node { index, text: label.unwrap_or_else(|| id.to_owned()), diamond });
    Ok(index)
}

/// Mermaid character escapes start with a hash. Decode them once, before quoting plain text for XML.
fn decode_label(raw: &str) -> Result<String, &'static str> {
    let label = if let Some(rest) = raw.strip_prefix('"') { rest.strip_suffix('"').ok_or("a quoted label needs a closing quote")? } else { raw };
    if label.contains('"') {
        return Err("use #quot; for a quotation mark inside a label");
    }
    if label.len() > MAX_LABEL_BYTES {
        return Err("labels must be at most 256 bytes without control characters");
    }
    let mut parts = label.split('#');
    let mut decoded = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let Some((code, rest)) = part.split_once(';').filter(|(code, _)| !code.is_empty() && code.bytes().all(|c| c.is_ascii_alphanumeric())) else {
            decoded.push('#');
            decoded.push_str(part);
            continue;
        };
        let ch = match code {
            "quot" => '"',
            "apos" => '\'',
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "nbsp" => '\u{a0}',
            _ => code.parse::<u32>().ok().and_then(char::from_u32).ok_or("unsupported Mermaid character escape")?,
        };
        decoded.push(ch);
        decoded.push_str(rest);
    }
    if decoded.chars().any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}')) {
        return Err("labels must be at most 256 bytes without control characters");
    }
    Ok(decoded)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn emit(direction: &str, nodes: BTreeMap<&str, Node>, edges: &[(usize, usize, String)]) -> String {
    let mut xml =
        String::from(r#"<mxGraphModel page="1" pageScale="1" pageWidth="1664" pageHeight="1152"><root><mxCell id="0"/><mxCell id="1" parent="0"/>"#);
    let mut nodes: Vec<Node> = nodes.into_values().collect();
    nodes.sort_unstable_by_key(|node| node.index);
    let reflected = matches!(direction, "BT" | "RL");
    let horizontal = matches!(direction, "LR" | "RL");
    let last = nodes.len().saturating_sub(1);
    for node in nodes {
        let slot = if reflected { last.saturating_sub(node.index) } else { node.index };
        let (col, row) = if horizontal { (slot % 8, slot / 8) } else { (slot / 8, slot % 8) };
        let (x, y) = (32 + col * 200, 32 + row * 130);
        let shape = if node.diamond { "rhombus" } else { "rectangle" };
        let value = escape(&node.text);
        let id = node.index + 2;
        xml.push_str(&format!(
            r#"<mxCell id="{id}" parent="1" vertex="1" value="{value}" style="shape={shape};whiteSpace=wrap;html=0;"><mxGeometry x="{x}" y="{y}" width="144" height="64" as="geometry"/></mxCell>"#
        ));
    }
    for (i, (from, to, label)) in edges.iter().enumerate() {
        let (id, from, to) = (MAX_NODES + 2 + i, from + 2, to + 2);
        let value = escape(label);
        xml.push_str(&format!(
            r#"<mxCell id="{id}" parent="1" edge="1" source="{from}" target="{to}" value="{value}" style="edgeStyle=orthogonalEdgeStyle;endArrow=block;html=0;"><mxGeometry relative="1" as="geometry"/></mxCell>"#
        ));
    }
    xml.push_str("</root></mxGraphModel>");
    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flowchart_becomes_an_editable_diagram_with_links() {
        let input = "flowchart LR\nA[Start & finish] -->|next| B{Choice}\nB --> A";
        let xml = graph(input.as_bytes()).unwrap();
        let drawing = diacraft_mxfile::read(xml.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap().doc;
        let page = drawing.pages.get(0).unwrap();
        assert_eq!(page.shapes.len(), 4);
        assert!(!page.connects.is_empty());
        assert!(xml.contains("Start &amp; finish"));
    }

    #[test]
    fn a_mermaid_suffix_does_not_preempt_recognized_diagrams() {
        let model = br#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/></root></mxGraphModel>"#;
        let picture = br#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"/>"#;
        let scene = br#"{"type":"excalidraw","version":2,"elements":[]}"#;
        for known in [model.as_slice(), picture.as_slice(), scene.as_slice(), b"PK\x03\x04"] {
            assert!(!file_is_mermaid("graph.mmd", known));
        }
        assert!(file_is_mermaid("graph.MERMAID", b"flowchart LR\nA --> B"));
        assert!(!file_is_mermaid("graph.txt", b"flowchart LR\nA --> B"));
    }

    #[test]
    fn refuses_unsupported_statements_with_their_line() {
        let error = graph(b"flowchart TD\nA --> B\nsubgraph ignored").unwrap_err();
        assert!(error.contains("line 3") && error.contains("expected a node"), "{error}");
    }

    #[test]
    fn directives_are_not_comments_and_arrows_in_labels_are_text() {
        let error = graph(b"%% a comment\n%%{init: {}}%%\nflowchart TD\nA").unwrap_err();
        assert_eq!(error, "Mermaid line 2: directives are not supported");
        let xml = graph(b"graph LR\nA[\"literal --> #quot;#65;#quot;\"] -->|#amp;| B").unwrap();
        assert!(xml.contains("literal --&gt; &quot;A&quot;"));
        assert!(xml.contains(r#"value="&amp;""#));
    }
}
