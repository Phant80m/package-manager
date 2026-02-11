use super::Package;
use crate::{custom_format, term_size};
use indicatif::{ProgressBar, ProgressStyle};
use std::fs;
use walkdir::WalkDir;

use miette::IntoDiagnostic;
use std::path::{Path, PathBuf};

impl Package {
    pub fn install(self) -> miette::Result<()> {
        let lib_count = WalkDir::new(&self.path.join("lib")).into_iter().count();
        let bin_count = WalkDir::new(&self.path.join("bin")).into_iter().count();
        let total = lib_count + bin_count;
        let mut bar = ProgressBar::new(total as u64);

        bar.set_style(
            ProgressStyle::with_template(&custom_format(term_size() - ((term_size() * 2) / 3) + 6))
                .unwrap()
                .progress_chars("━━"),
        );
        fn copy_files(
            src: &Path,
            dest: impl Into<PathBuf>,
            bar: &mut ProgressBar,
        ) -> miette::Result<()> {
            let dest = dest.into();
            for entry in WalkDir::new(src).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    let relative_path = path.strip_prefix(&src).unwrap();
                    let dest = dest.join(relative_path.file_name().unwrap());

                    fs::copy(path, dest).into_diagnostic()?;
                    bar.inc(1)
                }
            }
            Ok(())
        }
        copy_files(&self.path.join("bin"), "./fakeroot/usr/bin", &mut bar)?;
        copy_files(&self.path.join("bin"), "./fakeroot/usr/bin", &mut bar)?;
        bar.finish_with_message(format!(
            "Installed ({} {})",
            &self.name,
            &self.version,
            // &output
            //     .canonicalize()
            //     .expect("failed to canoncalize path")
            //     .display(),
        ));

        Ok(())
    }
}
