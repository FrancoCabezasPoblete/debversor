mod cli;
mod index;

use cli::parse_cli;
use index::fetch_versions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = parse_cli()?;

    let versions = fetch_versions(&config.distro, &config.arch, &config.packages).await?;

    for pkg in &config.packages {
        match versions.get(pkg) {
            Some(v) => println!("{pkg}: {v}"),
            None => println!("{pkg}: not found"),
        }
    }

    Ok(())
}
