use std::path::PathBuf;

use hondana_adapters::desktop::{PROBE_SCRIPT, WAITING_READERS, reader_program, store_code, store_collector};
use hondana_domain::Store;

const SAMPLE_ID: &str = "12345678";

fn main() -> std::io::Result<()> {
    let out = std::env::args_os().nth(1).map_or_else(PathBuf::new, PathBuf::from);
    std::fs::create_dir_all(&out)?;
    for store in Store::ALL {
        std::fs::write(out.join([store_code(store), ".js"].concat()), store_collector(store))?;
    }
    for store in WAITING_READERS {
        let program = reader_program(store, SAMPLE_ID).map_err(std::io::Error::other)?;
        std::fs::write(out.join([store_code(store), "-reader.js"].concat()), program)?;
    }
    std::fs::write(out.join("probe.js"), PROBE_SCRIPT)
}
