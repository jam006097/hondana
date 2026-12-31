use std::io::Write;

use hondana_adapters::desktop::{UpdateRelease, update_manifest};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [version, arch, signature_file, pub_date] = args.as_slice() else {
        return Err(std::io::Error::other(
            "使い方: write_update_manifest <版> <arch> <署名ファイル> <日時>",
        ));
    };
    let release = UpdateRelease::new(version, arch).ok_or_else(|| {
        std::io::Error::other("版は 1.2.3 の形、arch は aarch64 か x86_64")
    })?;
    let signature = std::fs::read_to_string(signature_file)?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{}", release.file_name())?;
    writeln!(
        out,
        "{}",
        update_manifest(&release, signature.trim(), pub_date)
    )
}
