//! Embed source identities for checkpoint compatibility, including newly added modules.
use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Write},
    path::Path,
};

#[path = "src/import/kicad_footprint_library/identity_inputs.rs"]
mod footprint;
#[path = "src/library_store/migration/sealing_inputs.rs"]
mod sealing;

fn collect(path: &Path, inputs: &mut BTreeSet<String>) -> io::Result<()> {
    println!("cargo:rerun-if-changed={}", path.display());
    if fs::metadata(path)?.is_dir() {
        for child in fs::read_dir(path)? {
            let child = child?;
            let name = child.file_name();
            let name = name.to_str().expect("Rust source paths are UTF-8");
            if matches!(name, "tests" | "tests.rs" | "fixtures")
                || name.ends_with("_tests")
                || name.ends_with("_tests.rs")
            {
                continue;
            }
            collect(&child.path(), inputs)?;
        }
    } else if path.extension().is_some_and(|ext| ext == "rs") {
        inputs.insert(
            path.to_str()
                .unwrap()
                .replace(std::path::MAIN_SEPARATOR, "/"),
        );
    }
    Ok(())
}

fn main() -> io::Result<()> {
    for (name, roots) in [
        ("footprint", footprint::INPUTS),
        ("sealing", sealing::INPUTS),
    ] {
        let mut inputs = BTreeSet::new();
        for root in roots {
            collect(Path::new(root), &mut inputs)?;
        }
        let target =
            Path::new(&env::var_os("OUT_DIR").unwrap()).join(format!("{name}_sources.bin"));
        let mut table = io::BufWriter::new(fs::File::create(target)?);
        for path in inputs {
            let source = fs::read(&path)?;
            table.write_all(&(path.len() as u64).to_be_bytes())?;
            table.write_all(path.as_bytes())?;
            table.write_all(&(source.len() as u64).to_be_bytes())?;
            table.write_all(&source)?;
        }
        table.flush()?;
    }
    Ok(())
}
