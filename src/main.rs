use clap::Parser;
use memes::DistroMeme;
use std::io::Write;

mod memes;
mod render;
mod sysinfo;

#[derive(Parser, Debug)]
#[command(version, about = "Мемный системный fetch (memfetch) — neofetch с сатирой.")]
struct Args {
    #[arg(long = "json", short = 'j', help = "Вывести результат в формате JSON")]
    json: bool,

    #[arg(long = "no-roast", help = "Отключить сатирическое описание дистрибутива")]
    no_roast: bool,

    #[arg(long = "safe", short = 's', help = "Смягчённый режим шуток")]
    safe: bool,

    #[arg(long = "mild", help = "Синоним --safe")]
    mild: bool,

    #[arg(
        long = "distro",
        short = 'd',
        value_name = "NAME",
        help = "Подменить идентификатор дистрибутива (для тестирования без виртуальной машины)"
    )]
    distro: Option<String>,

    #[arg(
        long = "width",
        value_name = "COLS",
        help = "Ширина терминала в колонках (по умолчанию COLUMNS или 80)"
    )]
    width: Option<usize>,
}

fn main() {
    let args = Args::parse();
    let safe = args.safe || args.mild;

    let mut info = sysinfo::detect();
    if let Some(id) = &args.distro {
        info.distro_id = id.clone();
    }

    let meme: DistroMeme = memes::get(&info.distro_id, safe);
    let use_color = std::env::var("NO_COLOR").is_err()
        && std::env::var("TERM").map_or(true, |t| t != "dumb");

    if args.json {
        let json = render::to_json(&info, &meme, args.no_roast);
        println!("{}", json);
    } else {
        let out = render::render(&info, &meme, args.no_roast, use_color, args.width);
        print!("{}", out);
        let _ = std::io::stdout().flush();
    }
}
