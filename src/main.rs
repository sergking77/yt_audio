use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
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

    // Домашняя папка: USERPROFILE на Windows, HOME на macOS/Linux
    let home = env::var("USERPROFILE")
        .or_else(|_| env::var("HOME"))
        .expect("Не удалось определить домашнюю папку");

    let mut template = PathBuf::from(home);
    template.push("Downloads");
    template.push("%(title)s.%(ext)s");

    let result = Command::new("yt-dlp")
        .args([
            "-x",
            "--audio-format", "mp3",
            "--no-playlist",
            "-o",
        ])
        .arg(&template)
        .args(["--", url])
        .status();

    match result {
        Ok(status) if status.success() => println!("Готово! Файл в папке Downloads."),
        Ok(_) => println!("yt-dlp завершился с ошибкой. Проверьте ссылку и наличие ffmpeg."),
        Err(_) => println!("Не удалось запустить yt-dlp. Он установлен и есть в PATH?"),
    }
}