use jysnexus_core::watcher::{spawn_multi_watcher, spawn_watcher};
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

fn wait_for_count(count: &Arc<Mutex<usize>>, at_least: usize, timeout: Duration) -> bool {
    let started = std::time::Instant::now();
    while started.elapsed() < timeout {
        if *count.lock().unwrap() >= at_least {
            return true;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    false
}

#[test]
fn watcher_converge_criacao_alteracao_remocao_e_recriacao_tools() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).unwrap();
    let count = Arc::new(Mutex::new(0usize));
    let callback_count = count.clone();
    let mut handle = spawn_watcher(&tools, Duration::from_millis(100), move || {
        *callback_count.lock().unwrap() += 1;
    })
    .unwrap();

    let folder = tools.join("nova");
    std::fs::create_dir(&folder).unwrap();
    assert!(wait_for_count(&count, 1, Duration::from_secs(5)));

    let baseline = *count.lock().unwrap();
    std::fs::write(folder.join("jys.json"), b"{}").unwrap();
    assert!(wait_for_count(&count, baseline + 1, Duration::from_secs(5)));

    let baseline = *count.lock().unwrap();
    std::fs::write(folder.join("jys.json"), br#"{"schemaVersion":1}"#).unwrap();
    assert!(wait_for_count(&count, baseline + 1, Duration::from_secs(5)));

    let baseline = *count.lock().unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(wait_for_count(&count, baseline + 1, Duration::from_secs(5)));

    let baseline = *count.lock().unwrap();
    std::fs::remove_dir_all(&tools).unwrap();
    assert!(wait_for_count(&count, baseline + 1, Duration::from_secs(5)));

    std::fs::create_dir_all(&tools).unwrap();
    assert!(wait_for_count(&count, baseline + 2, Duration::from_secs(5)));

    let baseline = *count.lock().unwrap();
    let after_recreate = tools.join("depois");
    std::fs::create_dir(&after_recreate).unwrap();
    assert!(wait_for_count(&count, baseline + 1, Duration::from_secs(5)));

    let baseline = *count.lock().unwrap();
    handle.stop();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(*count.lock().unwrap(), baseline);
    handle.stop();
}

#[test]
fn multi_watcher_observa_pastas_vigiadas_e_filtra_ruido() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools");
    let watched = dir.path().join("watched");
    let sub_tool = watched.join("ferramenta-x");
    let noisy_git = watched.join(".git");
    std::fs::create_dir_all(&tools).unwrap();
    std::fs::create_dir_all(&sub_tool).unwrap();
    std::fs::create_dir_all(&noisy_git).unwrap();

    let count = Arc::new(Mutex::new(0usize));
    let cb_count = count.clone();
    let mut handle = spawn_multi_watcher(
        &tools,
        std::slice::from_ref(&watched),
        Duration::from_millis(50),
        move || {
            *cb_count.lock().unwrap() += 1;
        },
    )
    .unwrap();

    std::thread::sleep(Duration::from_millis(100));
    // Mudança em .git não deve disparar evento.
    std::fs::write(noisy_git.join("index"), b"noisy").unwrap();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(*count.lock().unwrap(), 0);

    // Mudança em jys.json na subpasta vigiada deve disparar.
    std::fs::write(sub_tool.join("jys.json"), b"{}").unwrap();
    assert!(wait_for_count(&count, 1, Duration::from_secs(5)));

    handle.stop();
}
