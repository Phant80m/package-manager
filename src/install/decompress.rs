use super::Package;
use crate::{custom_format, term_size};
use indicatif::{ProgressBar, ProgressStyle};
use std::io::Seek;

use miette::IntoDiagnostic;
use std::fs::File;
use tar::Archive;
use xz::read::XzDecoder;
//
impl Package {
    pub fn from_tar(self) -> miette::Result<Package> {
        // let output = PathBuf::from("./pkg").join(&self.name);
        let output = self.tempdir.path().join(&self.name);
        let mut tar_xz = File::open(&self.path).into_diagnostic()?;
        let tar = XzDecoder::new(&tar_xz);
        let mut archive = Archive::new(tar);
        // if output not exists!
        if !&output.exists() {
            std::fs::create_dir(&output).into_diagnostic()?;
        }
        // total archive
        let total = archive.entries().into_diagnostic()?.count();
        // create bar
        let bar = ProgressBar::new(total as u64);

        bar.set_style(
            ProgressStyle::with_template(&custom_format(term_size() - ((term_size() * 2) / 3) + 6))
                .unwrap()
                .progress_chars("━━"),
        );
        // set file to begining
        tar_xz.seek(std::io::SeekFrom::Start(0)).into_diagnostic()?;
        // re init archive
        let tar = XzDecoder::new(tar_xz);
        let mut archive = Archive::new(tar);
        //
        for entry in archive.entries().into_diagnostic()? {
            let mut entry = entry.into_diagnostic()?;
            // set bar message as
            bar.set_message(format!(
                "\n extracting: {}",
                &entry
                    .path()
                    .into_diagnostic()?
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
            ));
            bar.inc(1);
            if !entry.unpack_in(&output).into_diagnostic()? {
                panic!("error: sketchy tar tried to unpack outside its root.")
            }
        }
        bar.finish_with_message(format!(
            "Unpacked ({} {})",
            &self.name,
            &self.version,
            // &output
            //     .canonicalize()
            //     .expect("failed to canoncalize path")
            //     .display(),
        ));
        Ok(Package {
            path: output,
            name: self.name,
            version: self.version,
            tempdir: self.tempdir,
        })
    }
}
