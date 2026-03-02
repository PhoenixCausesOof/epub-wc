use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;
use epub::doc::EpubDoc;
use walkdir::WalkDir;
use words_count::WordsCount;

/// A CLI program to count words in EPUB files.
#[derive(Debug, Parser)]
struct Args {
    /// (Epub) files to count the words of. Supports and recursively walks directories.
    targets: Vec<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut total = WordsCount::default();

    for path in args.targets {
        if path.is_dir() {
            for file in WalkDir::new(path).into_iter().filter_map(|f| {
                let f = f.ok()?;
                let ext = f.path().extension();

                if let Some(ext) = ext
                    && ext == "epub"
                {
                    return Some(f);
                }

                None
            }) {
                let mut doc = EpubDoc::new(file.path())?;
                let len = doc.spine.len();

                for _ in 1..len {
                    doc.go_next();

                    let (contents, _) = doc
                        .get_current_str()
                        .with_context(|| "failed to read epub chapter content")?;
                    let wc = words_count::count(contents);

                    total += wc;
                }
            }
        } else if path.is_file()
            && let Some(ext) = path.extension()
            && ext == "epub"
        {
            let mut doc = EpubDoc::new(&path)?;
            let len = doc.spine.len();

            for _ in 1..len {
                doc.go_next();

                match doc.get_current_str() {
                    Some((contents, _)) => {
                        let wc = words_count::count(contents);

                        total += wc;
                    }
                    None => {
                        eprintln!(
                            "error: failed to read chapter '{}' of {:?} (possibly corrupted)",
                            doc.get_current_id().unwrap_or("N/A".to_owned()),
                            path
                        );
                    }
                }
            }
        }
    }

    println!("{total:#?}");

    Ok(())
}
