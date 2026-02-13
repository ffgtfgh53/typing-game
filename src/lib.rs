// use regex::Regex;

// pub struct Word {
//     //Word with maximum length of 63
//     word: String,
//     length: u8,
//     difficulty: u8,
// }

// impl Word {
//     pub fn build<T: ToString>(
//         word: T,
//     ) -> Result<Word, String> {
//         let word_string = word.to_string();
//         let word_length = word_string.len();
//         if word_length > 255 {
//             Err(format!("Error: Word exceeded limit of 255 characters, word was {word_string}"))
//         } else if word_length < 1 {
//             Err(format!("Error: Word is too short (empty string)"))
//         } else {
//             let word_length: u8 = word_length.try_into().expect("Number should satisfy checked bounds");
//             let check_diff = Regex::new(r"");
//             let difficulty = f32::ln(word_length as f32)
//                                     + (word_length as f32).powf(2.0) / 500.0
//                                     + ;
//             Ok(Word { 
//                 word: word_string, 
//                 length: word_length, 
//                 difficulty: difficulty.round() as u8})
//         }
//     }
// }

use std::str::FromStr;

use pancurses::{Window};

use sqlx::{ConnectOptions, Connection, Row};
use sqlx::sqlite::{SqliteConnectOptions};

use tokio::runtime::Runtime;


async fn get_word(difficulty: u8) 
    -> Result<String, Box<dyn std::error::Error>> 
{
    let opts: SqliteConnectOptions = SqliteConnectOptions
                    ::from_str("sqlite://wordlist.sqlite")?
                    .read_only(true);
    let mut conn = opts.connect().await?;
    let res = conn.transaction(
        |txn| Box::pin(
            async move {
                sqlx::query(
                    "select * from words where DIFFICULTY = $1 order by random() limit 1"
                ).bind(difficulty)
                .fetch_optional(&mut **txn).await
                }
            ) 
        ).await?;
    match (res, difficulty) {
        (Some(row), _) => Ok(row.try_get("WORD")?),
        (None, diff) if diff > 6 => Box::pin(get_word(diff-1)).await,
        (None, diff) => Box::pin(get_word(diff - 1)).await,
    }
}

pub fn mainloop(root: &Window) 
    -> Result<(), String> 
{
    let window = root.subwin(
        root.get_max_y(), 
        root.get_max_x(), 
        0, 0)
        .or(Err("Error occured when creating window"))?;
    window.keypad(true);
    window.draw_box(0, 0);
    window.mvprintw(0, 3, "Typing game");
    let rt = Runtime::new().unwrap();
    loop {
        let a = rt.handle()
                                    .block_on(get_word(5))
                                    .map_err(|e|e.to_string())?;
        window.mvprintw(10, 10, a);
        window.nodelay(false);
        match window.getch() {
            Some(pancurses::Input::Character('q')) => return Ok(()),
            _ => (),
        };
    }
}