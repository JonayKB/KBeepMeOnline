// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `--nudge invisible|pixel`: hace un solo movimiento y sale, sin ventana ni bandeja.
    // Lo usa tools/idle-probe para comprobar desde fuera que otras apps lo ven como uso.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--nudge") {
        let ok = kb_keep_online_lib::nudge_once(args.get(i + 1).map(String::as_str).unwrap_or("invisible"));
        std::process::exit(if ok { 0 } else { 1 });
    }
    kb_keep_online_lib::run()
}
