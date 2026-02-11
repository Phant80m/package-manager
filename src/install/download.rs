use super::Package;
use crate::{custom_dl_format, term_size};
use indicatif::{ProgressBar, ProgressStyle};
use miette::IntoDiagnostic;
use std::io::{Cursor, Read};
use std::{fs::File, io::copy, path::PathBuf};

use tempfile::TempDir;
const CHUNK_SIZE: usize = 10;
impl Package {
    pub fn download(url: &str) -> miette::Result<Package> {
        let temp_dir = TempDir::new().into_diagnostic().unwrap();
        // let tmp_dir = tempfile::NamedTempFile::new().into_diagnostic().unwrap();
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
        let bar = ProgressBar::new(expected_len as u64);
        bar.set_message("Downloading");
        bar.set_style(
            ProgressStyle::with_template(&custom_dl_format(
                term_size() - ((term_size() * 2) / 3) + 6,
            ))
            .unwrap()
            .progress_chars("━━"),
        );
        bar.set_message(format!("Downloading: {}", package_name));

        // response
        let mut dest: (File, PathBuf) = {
            let extension = &PathBuf::from(url)
                .extension()
                .expect("a file extension present")
                .to_string_lossy()
                .to_string();
            let fname = temp_dir.path().join(package_name).with_extension(extension);
            loop {
                // Grow our buffer, read to it, and store the number of written bytes
                // Note that we won't always read exactly CHUNK_SIZE bytes, so sometimes we
                buffer.extend_from_slice(&[0; CHUNK_SIZE]);
                let chunk = &mut buffer.as_mut_slice()[buf_len..buf_len + CHUNK_SIZE];
                let read_bytes = reader.read(chunk).expect("error reading stream");
                buf_len += read_bytes;

                bar.set_position(buf_len as u64);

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
        let pkg = &package_name.split('-').collect::<Vec<&str>>();
        let name = pkg[0].to_string();
        let version = pkg[1].to_string();
        bar.finish_with_message(format!(
            "Downloaded ({} {})",
            &name,
            &version,
            // &output
            //     .canonicalize()
            //     .expect("failed to canoncalize path")
            //     .display(),
        ));
        // bar.finish_and_clear();
        // check temp dir location
        // println!("{}", dest.1.display());
        Ok(Package {
            path: dest.1,
            name,
            version,
            tempdir: temp_dir,
        })
    }
}
