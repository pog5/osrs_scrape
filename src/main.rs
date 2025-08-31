use rayon::prelude::*;
use regex::Regex;
use std::collections::HashMap;
use std::env::current_dir;
use std::fs;
use std::fs::{create_dir, remove_dir_all};
use std::io::{Read, Write};
use std::time::Duration;
use chrono::Utc;
use ureq::Agent;
use urlencoding::decode;

fn main() {
    println!("OSRS Music Scraper: Welcome");
    let start_time = Utc::now().time();

    let config = Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(500)))
        .build();

    let agent: Agent = config.into();

    let root_music_re = Regex::new(r#"a href="(/w/File:.*.ogg)" "#).unwrap();

    let root_hay = agent.get("https://oldschool.runescape.wiki/w/Music")
        .header("User-Agent", "OSRS_Music_Scraper/1.0")
        .call().unwrap()
        .body_mut()
        .read_to_string()
        .unwrap();

    let mut music_urls = HashMap::new();

    for (_, [url]) in root_music_re.captures_iter(&*root_hay).map(|c| c.extract()) {
        let file_name = url.strip_prefix("/w/File:").unwrap();
        let decoded = decode(file_name).unwrap().to_string();

        music_urls.insert(decoded, "https://oldschool.runescape.wiki/images/".to_owned() + file_name);
    }

    let download_dir = current_dir().unwrap().join("downloaded_music");
    if download_dir.exists() {
        remove_dir_all(&download_dir).expect("cannot remove downloaded music dir");
    }
    create_dir(&download_dir).unwrap();

    music_urls.par_iter().for_each(|(file_name, url)| {
        println!("Downloading {}", url);
        match agent.get(url).call() {
            Ok(mut response) => {
                let file_path = download_dir.join(file_name);
                match fs::OpenOptions::new().create(true).write(true).open(&file_path) {
                    Ok(mut file) => {
                        let mut reader = response.body_mut().as_reader();
                        let mut buffer = [0; 4096];
                        while let Ok(n) = reader.read(&mut buffer) {
                            if n == 0 {
                                break;
                            }
                            let _ = file.write_all(&buffer[..n]);
                        }
                        println!("Saved to {}", file_name);
                    },
                    Err(e) => eprintln!("Failed to open file {}: {}", file_path.display(), e),
                }
            },
            Err(e) => eprintln!("Failed to download {}: {}", url, e),
        }
    });

    let end_time = Utc::now().time();
    let diff = end_time - start_time;
    println!("Total time taken to run is {:?}", diff);
}
