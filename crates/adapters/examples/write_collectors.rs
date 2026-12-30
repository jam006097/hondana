use std::path::PathBuf;

use hondana_adapters::desktop::{PROBE_SCRIPT, store_code, store_collector};
use hondana_domain::Store;

fn main() -> std::io::Result<()> {
    let out = std::env::args_os().nth(1).map_or_else(PathBuf::new, PathBuf::from);
    std::fs::create_dir_all(&out)?;
    for store in Store::ALL {
        std::fs::write(out.join([store_code(store), ".js"].concat()), store_collector(store))?;
    }
    std::fs::write(out.join("probe.js"), PROBE_SCRIPT)
}
