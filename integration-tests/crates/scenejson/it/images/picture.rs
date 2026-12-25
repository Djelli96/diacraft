//! Pictures made in memory, including the older plain JSON payloads.
use base64::{Engine as _, engine::general_purpose::STANDARD};
use diacraft_scenejson::{Limits, picture, write::carrier};

const SVG: &[u8] = b"<svg></svg>";
const TYPE: &[u8] = b"application/vnd.excalidraw+json";
const SCENE: &str = r#"{"type":"excalidraw","name":"宮城 🖋","elements":[]}"#;

fn png() -> Vec<u8> {
    let mut v = Vec::new();
    {
        let mut w = png::Encoder::new(&mut v, 1, 1).write_header().unwrap();
        w.write_image_data(&[27]).unwrap();
    }
    v
}

fn svg(version: &str, data: &[u8]) -> Vec<u8> {
    format!("<svg>\n<metadata>\n<!-- payload-type:application/vnd.excalidraw+json -->\n{version}\n<!-- payload-start -->\n{}\n<!-- payload-end -->\n</metadata></svg>", STANDARD.encode(data)).into_bytes()
}

#[test]
fn the_writers_two_pictures_carry_the_same_scene() {
    let scene = SCENE.as_bytes();
    for file in [carrier::png(&png(), scene).unwrap(), carrier::svg(SVG, scene).unwrap()] {
        let found = picture::find(&file).expect("a scene");
        assert_eq!(found.decode(&Limits::default()).unwrap(), scene);
        for limits in [
            Limits { max_file_bytes: scene.len() - 1, ..Default::default() },
            Limits { max_live_bytes: 256, ..Default::default() },
            Limits { max_json_depth: 0, ..Default::default() },
        ] {
            assert!(found.decode(&limits).unwrap_err().words.contains("limit"));
        }
    }
}

#[test]
fn plain_scene_before_iend_and_inside_older_metadata() {
    let mut file = diacraft_container::png_text::insert(&png(), TYPE, SCENE.as_bytes(), 4096).unwrap();
    let chunk: Vec<_> = file.drain(33..33 + TYPE.len() + 13 + SCENE.len()).collect();
    file.splice(file.len() - 12..file.len() - 12, chunk);
    for input in [file, svg("", SCENE.as_bytes()), svg("<!-- payload-version:1 -->", SCENE.as_bytes())] {
        let found = picture::find(&input).unwrap();
        assert_eq!(found.decode(&Limits::default()).unwrap(), SCENE.as_bytes());
    }
}

#[test]
fn ignores_plain_pictures_and_metadata_lookalikes() {
    for data in [png(), SVG.to_vec(), String::from_utf8(svg("", SCENE.as_bytes())).unwrap().replace("metadata", "desc").into_bytes()] {
        assert!(picture::find(&data).is_none());
    }
    let mut cut = carrier::png(&png(), SCENE.as_bytes()).unwrap();
    cut[33..37].fill(255);
    assert!(picture::find(&cut).is_none());
}

#[test]
fn refuses_bad_checksum_unknown_version_and_a_non_byte_in_the_envelope() {
    let mut bad = carrier::png(&png(), SCENE.as_bytes()).unwrap();
    bad[41 + TYPE.len() + 1] ^= 1;
    let version = svg("<!-- payload-version:3 -->", SCENE.as_bytes());
    let invalid = svg("<!-- payload-version:2 -->", br#"{"encoding":"bstring","compressed":false,"encoded":"\u2600"}"#);
    for input in [bad, version, invalid] {
        let error = picture::find(&input).unwrap().decode(&Limits::default()).unwrap_err();
        assert!(error.words.contains("damaged"), "{error}");
    }
}

#[test]
fn a_version_one_wrapper_is_utf8_around_a_binary_string() {
    let binary: String = SCENE.bytes().map(char::from).collect();
    let data = serde_json::to_vec(&serde_json::json!({"encoding":"bstring","compressed":false,"encoded":binary})).unwrap();
    let file = svg("<!-- payload-version:1 -->", &data);
    assert_eq!(picture::find(&file).unwrap().decode(&Limits::default()).unwrap(), SCENE.as_bytes());
}

#[test]
fn expansion_and_deep_wrapper_stop_before_a_scene_is_built() {
    let large = format!(r#"{{"type":"excalidraw","name":"{}"}}"#, "a".repeat(2 << 20));
    let file = carrier::svg(SVG, large.as_bytes()).unwrap();
    let err = picture::find(&file).unwrap().decode(&Limits::default()).unwrap_err();
    assert!(err.words.contains("limit"), "{err}");

    let nested = format!(r#"{{"encoding":"bstring","compressed":false,"encoded":"x","extra":{}0{}}}"#, "[".repeat(12), "]".repeat(12));
    let file = svg("<!-- payload-version:2 -->", nested.as_bytes());
    let err = picture::find(&file).unwrap().decode(&Limits::default()).unwrap_err();
    assert!(err.words.contains("limit"), "{err}");
}

#[test]
fn every_truncation_and_single_byte_mutation_stays_bounded() {
    let scene = SCENE.as_bytes();
    let limits = Limits { max_file_bytes: 256, max_live_bytes: 1 << 20, ..Default::default() };
    for mut file in [carrier::png(&png(), scene).unwrap(), carrier::svg(SVG, scene).unwrap()] {
        for i in 0..file.len() {
            if let Some(found) = picture::find(&file[..i])
                && let Ok(data) = found.decode(&limits)
            {
                assert_eq!(data, scene);
            }
            file[i] ^= 0xff;
            if let Some(found) = picture::find(&file)
                && let Ok(data) = found.decode(&limits)
            {
                assert!(data.len() <= limits.max_file_bytes);
            }
            file[i] ^= 0xff;
        }
    }
}
