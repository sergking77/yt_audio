use std::io::{self, Write};
use std::process::Command;

fn main() {
    print!("Вставьте ссылку на видео: ");
    io::stdout().flush().unwrap();

    let mut url = String::new();
    io::stdin()
        .read_line(&mut url)
        .expect("Не удалось прочитать строку");
    let url = url.trim();

    if url.is_empty() {
        println!("Ссылка не указана.");
        return;
    }

    let result = Command::new("yt-dlp")
        .args([
            "-x",
            "--audio-format", "mp3",
            "--no-playlist",
            "-o", "%(title)s.%(ext)s",
            "--",
            url,
        ])
        .status();

    match result {
        Ok(status) if status.success() => println!("Готово!"),
        Ok(_) => println!("yt-dlp завершился с ошибкой. Проверьте ссылку и наличие ffmpeg."),
        Err(_) => println!("Не удалось запустить yt-dlp. Он установлен и есть в PATH?"),
    }
}