use std::{thread::sleep, time::Duration};
use terminal_size::terminal_size;

fn main() {
    loop {
        println!(
            "Terminal Size: ({:?})",
            terminal_size(),
        );
        sleep(Duration::from_secs(1));
    }
}
