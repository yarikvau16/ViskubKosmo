use std::process::Command;

    pub fn clear_console() {
        if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(&["/C", "cls"])
                .status()
                .unwrap();
        } else {
            Command::new("clear")
                .status()
                .unwrap();
        }
    }
    pub fn clear_ansi() {
        print!("\x1B[2J\x1B[1;1H");
    }
