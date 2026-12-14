//! Read both an arbitrary file and a bounded fragment inside an otherwise valid process.
#![no_main]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use libfuzzer_sys::fuzz_target;

fn check(bytes: &[u8]) {
    match diacraft_bpmn::read(bytes, 16 << 20) {
        Ok(process) => {
            for item in process.elements {
                if let Some(b) = item.bounds {
                    assert!(b.x.is_finite() && b.y.is_finite() && b.width.is_finite() && b.height.is_finite());
                }
            }
            for flow in process.flows {
                assert!(flow.waypoints.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
            }
        }
        Err(error) => assert!(!error.to_string().is_empty()),
    }
}

fuzz_target!(|bytes: &[u8]| {
    check(bytes);
    let mut xml = br#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p"><startEvent id="a"/>"#.to_vec();
    xml.extend(bytes.iter().take(4096).copied());
    xml.extend_from_slice(br#"<task id="b"/><sequenceFlow id="f" sourceRef="a" targetRef="b"/></process></definitions>"#);
    check(&xml);
});
