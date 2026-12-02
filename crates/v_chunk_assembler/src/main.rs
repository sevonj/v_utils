// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: sevonj
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use v_chunk_assembler::{assemble_chunk, break_chunk};
use v_types::Chunk;

/// Chunk (dis)assembler.
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Separate a chunk file into individual blocks
    Break {
        input: PathBuf,
        /// Defaults to folder next to input file
        output: Option<PathBuf>,
    },
    /// Reassemble blocks into a chunk file
    Assemble {
        /// chunk.toml file or containing folder
        input: PathBuf,
        /// Defaults to chunk file in the same folder
        output: Option<PathBuf>,
    },
}

fn main() {
    let args = Args::parse();

    match args.command {
        Commands::Break { input, output } => {
            let buf = std::fs::read(&input).expect("Failed to read input file");
            let chunk = Chunk::from_data(&buf, &mut 0).expect("Failed to parse chunk");

            let out_dir = output.unwrap_or_else(|| {
                let stem = input.file_stem().unwrap().to_str().unwrap();
                input.parent().unwrap().join(format!("{stem}_extracted"))
            });

            break_chunk(&chunk, &out_dir).expect("Failed to break chunk");
        }
        Commands::Assemble { mut input, output } => {
            if input.is_dir() {
                input = input.join("chunk.toml");
            }
            let parent_name = input
                .parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap();

            let out_file = output.unwrap_or_else(|| {
                input
                    .parent()
                    .unwrap()
                    .join(format!("{parent_name}_assembled.chunk_pc"))
            });

            assemble_chunk(&input, &out_file, true).expect("Failed to assemble chunk");
        }
    }

    println!("If you see this, the program finished without crashing.");
}
