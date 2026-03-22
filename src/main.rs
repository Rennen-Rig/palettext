use clap::{self, Parser};
use clap_stdin::FileOrStdin;
use color::{Rgba8, Srgb};

#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    #[arg(short, long, value_name = "SOURCE", default_value = "-")]
    input: FileOrStdin,

    name: Option<String>,
}

fn main() {
    let args = Args::parse();

    let mut data = vec!["GIMP Palette".to_string()];

    if let Some(name) = args.name {
        data.push(format!("Name: {name}"));
    }
    data.push("".to_string());

    let palette = data
        .into_iter()
        .chain(
            args.input
                .contents()
                .unwrap()
                .split("\n")
                .map(str::trim)
                .filter(|a| !a.is_empty())
                .map(|hex| {
                    let Rgba8 { r, g, b, a: _ } = color::parse_color(hex)
                        .unwrap_or_else(|err| panic!("{err}: value = {hex}"))
                        .to_alpha_color::<Srgb>()
                        .discard_alpha()
                        .to_rgba8();

                    // we add `hex` here as Aseprite has a bug where it
                    // cannot load `.gpl` files without colour names
                    format!("{r} {g} {b} {hex}")
                }),
        )
        .collect::<Vec<String>>()
        .join("\n");

    println!("{}", palette);
}
