use std::path::{Path, PathBuf};

use hondana_adapters::desktop::{
    PAGE_STATE_SCRIPT, PROBE_SCRIPT, READER_LOOK_SCRIPT, WAITING_READERS,
    reader_program, store_code, store_collector,
};
use hondana_domain::Store;

const SAMPLE_ID: &str = "12345678";

fn write(out: &Path, name: &[&str], program: &str) -> std::io::Result<()> {
    std::fs::write(out.join(name.concat()), program)
}

fn write_readers(out: &Path) -> std::io::Result<()> {
    for store in WAITING_READERS {
        let program =
            reader_program(store, SAMPLE_ID).map_err(std::io::Error::other)?;
        write(out, &[store_code(store), "-reader.js"], &program)?;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let out = std::env::args_os()
        .nth(1)
        .map_or_else(PathBuf::new, PathBuf::from);
    std::fs::create_dir_all(&out)?;
    for store in Store::ALL {
        write(&out, &[store_code(store), ".js"], store_collector(store))?;
    }
    write_readers(&out)?;
    write(&out, &["look.js"], READER_LOOK_SCRIPT)?;
    write(&out, &["state.js"], PAGE_STATE_SCRIPT)?;
    write(&out, &["probe.js"], PROBE_SCRIPT)
}
