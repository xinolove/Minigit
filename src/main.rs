mod command;
mod repository;
mod object;
mod storage;
mod error;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name="minigit")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {

    Init,

    Add {
        file: String,
    },

    Commit {
        #[arg(short)]
        m: String,
    },

    Status,

    Log,

    Checkout {
        commit_id: String,
    },
}

fn main() {
    let cli = Cli::parse();
   match cli.command {

    Commands::Init => {
        command::init::execute();
    }

    Commands::Add { file } => {
        command::add::execute(&file);
    }

    Commands::Commit { m } => {
        command::commit::execute(&m);
    }

    Commands::Status => {
        command::status::execute();
    }

    Commands::Log => {
        command::log::execute();
    }

    Commands::Checkout { commit_id } => {
        command::checkout::execute(&commit_id);
    }
}
}
