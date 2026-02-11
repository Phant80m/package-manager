#![allow(dead_code)]
use owo_colors::OwoColorize;
use package_manager::install::Package;
use package_manager::query::Query;
// query
fn main() -> miette::Result<()> {
    let mut count = 0;
    let max = (5) + 1;
    let query = Query::query("gc")?;
    for package in query {
        let color = match package.similarity {
            0 => owo_colors::AnsiColors::Green,
            1 => owo_colors::AnsiColors::Green,
            2 => owo_colors::AnsiColors::Yellow,
            3 => owo_colors::AnsiColors::Cyan,
            4 => owo_colors::AnsiColors::Blue,
            5 => owo_colors::AnsiColors::Magenta,
            6 => owo_colors::AnsiColors::Red,
            7 => owo_colors::AnsiColors::White,
            8 => owo_colors::AnsiColors::Black,
            _ => unreachable!(),
        };
        count += 1;
        if count == max {
            break;
        }

        println!("{}", package.result.color(color));
    }
    Ok(())
}

// install funcions
fn install_pkg() -> miette::Result<()> {
    let url = "https://github.com/Phant80m/zephpkgs/raw/main/coreutils-9.5-1.tar.xz";

    let pkg = Package::download(&url)?.from_tar()?;
    pkg.install()?;
    // println!("{:?}", pkg.path);

    Ok(())
}
