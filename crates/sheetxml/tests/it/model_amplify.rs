const SCENARIO: &str = "SHEETXML_AMPLIFY_SCENARIO";

/// A line of `/proc/self/status`, in kibibytes.
fn status_kib(key: &str) -> u64 {
    let text = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|r| r.trim_start_matches(':').split_whitespace().next().and_then(|x| x.parse().ok()))
        .unwrap_or(0)
}
        "said_once" => {
            let doc =
                decode_from(&document_text(9), &mut source, &MemBlobs::new(), &mut budget, &mut Vec::new()).expect("a file that says its sheet once");
        "written_in_full" => {
        "edited_everywhere" => {
        "big_model" => {
            let base = super::model_capacity::base_shape("typical");
    let script = "ulimit -v 3000000 && exec \"$0\" --exact model_amplify::amplify_child --ignored --nocapture --test-threads=1";
