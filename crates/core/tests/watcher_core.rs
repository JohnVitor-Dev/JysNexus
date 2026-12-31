use jysnexus_core::watcher::spawn_watcher;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn watcher_detecta_mudancas_e_stop_eh_limpo() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).unwrap();
    let count = Arc::new(Mutex::new(0usize));
    let callback_count = count.clone();
    let mut handle = spawn_watcher(&tools, Duration::from_millis(50), move || {
        *callback_count.lock().unwrap() += 1;
    })
    .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    std::fs::create_dir(tools.join("nova")).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    std::fs::write(tools.join("nova").join("jys.json"), b"{}").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert!(*count.lock().unwrap() >= 1);
    handle.stop();
    handle.stop();
}
