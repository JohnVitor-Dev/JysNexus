//! Casca Tauri 2 do JysNexus.
//!
//! Fase 2 (esqueleto): apenas a janela e o comando `ping`. A T5 substitui este arquivo pela
//! ponte completa com o `jysnexus-core` (estado, comandos, eventos e protocolo `jys-app://`).

#[tauri::command]
fn ping() -> &'static str {
    "pong"
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![ping])
        .run(tauri::generate_context!())
        .expect("erro ao executar o JysNexus");
}
