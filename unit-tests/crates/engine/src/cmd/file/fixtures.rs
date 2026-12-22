pub(crate) fn save_native(s: &mut Session, cmd: &str, path: &Path, target: std::path::PathBuf, kind: NativeKind) -> Result<Value> {
    let time = save_time(s, true);
    make_native(s, cmd, path, target, kind, time)?.commit(s, cmd)
}

