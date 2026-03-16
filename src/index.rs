use async_compression::tokio::bufread::GzipDecoder;
use futures::StreamExt;
use reqwest::Client;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::io::StreamReader;

pub async fn fetch_versions(
    distro: &str,
    arch: &str,
    packages: &[String],
) -> Result<HashMap<String, String>, Box<dyn Error>> {
    println!("Fetching package index for {} ({})...", distro, arch);
    let url = format!(
        "https://ftp.debian.org/debian/dists/{}/main/binary-{}/Packages.gz",
        distro, arch
    );

    let client = Client::new();
    let response = client.get(url).send().await?.error_for_status()?;

    let stream = response
        .bytes_stream()
        .map(|b| b.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e)));

    let reader = StreamReader::new(stream);

    let decoder = GzipDecoder::new(BufReader::new(reader));
    let mut lines = BufReader::new(decoder).lines();

    let wanted: HashSet<String> = packages.iter().cloned().collect();
    let mut results = HashMap::new();

    let mut current_pkg: Option<String> = None;

    while let Some(line) = lines.next_line().await? {
        if line.starts_with("Package: ") {
            let name = &line[9..];

            if wanted.contains(name) {
                current_pkg = Some(name.to_string());
            } else {
                current_pkg = None;
            }
        } else if line.starts_with("Version: ") {
            if let Some(pkg) = current_pkg.take() {
                let version = line[9..].to_string();
                results.insert(pkg, version);

                if results.len() == wanted.len() {
                    break;
                }
            }
        }
    }

    Ok(results)
}
