mod common;
mod index;
mod ingest;

use clap::{Parser, Subcommand, ValueEnum};
use std::process;

#[derive(Parser)]
#[command(name = "ft-bank", about = "FTUSA source bank indexer and importer")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, ValueEnum)]
enum PlatformFilter {
    All,
    Wordpress,
    Substack,
}

impl PlatformFilter {
    fn as_str(&self) -> &'static str {
        match self {
            PlatformFilter::All => "all",
            PlatformFilter::Wordpress => "wordpress",
            PlatformFilter::Substack => "substack",
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Rebuild all catalogs and lookup indexes from source frontmatter
    Index,
    /// Fetch public posts for a configured author (jehu, zer0h0urs)
    Ingest {
        /// Author folder name (for example: jehu, zer0h0urs)
        author: String,
        /// Limit fetch to one platform
        #[arg(long, value_enum, default_value_t = PlatformFilter::All)]
        only: PlatformFilter,
        /// Replace files that already exist
        #[arg(long)]
        overwrite: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let root = match common::find_repo_root() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {e}");
            process::exit(1);
        }
    };

    let result = match cli.command {
        Commands::Index => index::build_indexes(&root),
        Commands::Ingest {
            author,
            only,
            overwrite,
        } => ingest::run_ingest(&root, &author, only.as_str(), overwrite),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}
