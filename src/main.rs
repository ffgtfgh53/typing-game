use pancurses::{endwin, initscr};
use typing_game::mainloop;

mod init;

fn main() {
    let window = initscr();
    window.keypad(true);
    init::init();

    let _ = mainloop(&window);

    endwin();
}
