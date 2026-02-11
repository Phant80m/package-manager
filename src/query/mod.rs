#![allow(dead_code)]

// use std::path::PathBuf;
// use crate::{custom_dl_format, term_size};
use miette::IntoDiagnostic;
use std::io::{BufRead, BufReader, Cursor, Read};
use std::{fs::File, io::copy, path::PathBuf};

use indicatif::{ProgressBar /* ProgressStyle */};
// use levenshtein::levenshtein;
use distance::damerau_levenshtein;
// use owo_colors::OwoColorize;
// use std::path::{Path, PathBuf};
// use std::thread::{self, JoinHandle};
// use std::{ffi::OsStr, iter};
// use term_size::dimensions;

pub struct Query {
    // query: String,
    pub result: String,
    // cache: PathBuf,
    pub similarity: usize, // lower numer = more similar
}
impl Query {
    pub fn query(query: impl ToString) -> miette::Result<Vec<Query>> {
        let query = query.to_string();
        // let pkg_index_path =
        //     download("https://raw.githubusercontent.com/Phant80m/zephpkgs/main/package.index")?;
        let spin = ProgressBar::new_spinner();
        spin.enable_steady_tick(std::time::Duration::from_millis(100));
        let pkg_index_path = PathBuf::from("./data/package.index");
        let pkg_index = File::open(&pkg_index_path).into_diagnostic()?;

        let pkg_buffer = BufReader::new(pkg_index);

        let mut matches: Vec<Self> = Vec::new();

        for package in pkg_buffer.lines() {
            let package = package.into_diagnostic()?;
            let package = package.split('-').collect::<Vec<&str>>()[0];
            let mut lev = damerau_levenshtein(&query, &package);
            if lev > 5 {
                lev = 5
            }

            matches.push(Self {
                result: package.to_string(),
                similarity: lev,
            });
        }
        matches.sort_unstable_by_key(|k| k.similarity);
        spin.finish_and_clear();
        Ok(matches)
    }
}
fn download(url: &str) -> miette::Result<PathBuf> {
    const CHUNK_SIZE: usize = 10;
    let dir = PathBuf::from("./data");
    let resp = ureq::builder()
        .redirects(5)
        .build()
        .get(url)
        .call()
        .into_diagnostic()?;
    let expected_len = match resp.header("Content-Length") {
        Some(hdr) => hdr.parse().expect("can't parse number"),
        None => 100,
    };
    // package name
    let package_name = url.split('/').last().unwrap();
    let mut buf_len = 0usize;
    let mut buffer: Vec<u8> = Vec::with_capacity(expected_len);
    let mut reader = resp.into_reader();
    // let bar = ProgressBar::new(expected_len as u64);
    // bar.set_message("Downloading");
    // bar.set_style(
    //     ProgressStyle::with_template(&custom_dl_format(term_size() - ((term_size() * 2) / 3) + 6))
    //         .unwrap()
    //         .progress_chars("━━"),
    // );
    // bar.set_message(format!("Downloading: {}", package_name));

    // response
    let mut dest: (File, PathBuf) = {
        let extension = &PathBuf::from(url)
            .extension()
            .expect("a file extension present")
            .to_string_lossy()
            .to_string();
        let fname = dir.join(package_name).with_extension(extension);
        loop {
            // Grow our buffer, read to it, and store the number of written bytes
            // Note that we won't always read exactly CHUNK_SIZE bytes, so sometimes we
            buffer.extend_from_slice(&[0; CHUNK_SIZE]);
            let chunk = &mut buffer.as_mut_slice()[buf_len..buf_len + CHUNK_SIZE];
            let read_bytes = reader.read(chunk).expect("error reading stream");
            buf_len += read_bytes;

            // bar.set_position(buf_len as u64);

            // Break if our stream is empty
            if read_bytes == 0 {
                break;
            }
        }
        (
            File::create(&fname).expect("failed to create tempdir"),
            fname,
        )
    };
    buffer.truncate(buf_len);
    copy(&mut Cursor::new(buffer), &mut dest.0).expect("failed to copy byes to temp dir");
    if !&dest.1.exists() {
        panic!("error downloading file")
    }
    Ok(dest.1)
}
