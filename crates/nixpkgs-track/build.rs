use std::{env, fs, io::Write, path::PathBuf};

use clap::ValueEnum;
use clap_complete::{Generator, Shell};

const BIN: &str = "nixpkgs-track";

fn main() {
	let out_dir = env::var("OUT_DIR").unwrap();

	fs::create_dir_all(&out_dir).unwrap();

	for &shell in Shell::value_variants() {
		let filename = shell.file_name(BIN);
		let path = PathBuf::from(&out_dir).join(filename);

		// https://docs.rs/clap_complete/latest/clap_complete/env/
		let source = match shell {
			Shell::Fish => Some(format!("COMPLETE=fish {BIN} | source")),
			Shell::Bash => Some(format!("source <(COMPLETE=bash {BIN})")),
			Shell::Zsh => Some(format!("source <(COMPLETE=zsh {BIN})")),
			Shell::Elvish => Some(format!("eval (E:COMPLETE=elvish {BIN} | slurp)")),
			_ => None,
		};
		if let Some(source) = source {
			let mut file = fs::OpenOptions::new()
				.append(true)
				.create(true)
				.open(path.clone())
				.unwrap();
			writeln!(file, "{source}").unwrap();
		}
	}
}
