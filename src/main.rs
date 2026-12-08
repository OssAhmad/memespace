mod client;
mod model;
mod server;

use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use std::{net::SocketAddr, path::PathBuf};

#[derive(Parser)]
#[command(version, about = "Publish and restore versioned folders")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Start the local prototype HTTP server.
    Serve {
        #[arg(long, default_value = ".memespace-server")]
        data: PathBuf,
        #[arg(long, default_value = "127.0.0.1:8080")]
        bind: SocketAddr,
    },
    /// Create a single-use login invitation (server stopped).
    Invite {
        #[arg(long, default_value = ".memespace-server")]
        data: PathBuf,
        #[arg(long, value_enum)]
        kind: model::Kind,
        name: String,
    },
    /// Revoke a Mind's token and unused invites (server stopped).
    Revoke {
        #[arg(long, default_value = ".memespace-server")]
        data: PathBuf,
        name: String,
    },
    /// Exchange an invite read from MEMESPACE_INVITE for a token.
    Login {
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        server: String,
    },
    /// Publish this folder using MEMESPACE_TOKEN.
    Push {
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        server: String,
        #[arg(long)]
        public: bool,
        repo: String,
        folder: PathBuf,
    },
    /// Download the latest or a selected revision into a new directory.
    #[command(visible_alias = "clone")]
    Pull {
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        server: String,
        #[arg(long)]
        revision: Option<String>,
        repo: String,
        destination: PathBuf,
    },
}
fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Serve { data, bind } => tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?
            .block_on(server::serve(data, bind))?,
        Command::Invite { data, kind, name } => println!("{}", server::invite(&data, &name, kind)?),
        Command::Revoke { data, name } => server::revoke(&data, &name)?,
        Command::Login { server } => {
            let invite = std::env::var("MEMESPACE_INVITE")
                .context("set MEMESPACE_INVITE to your one-time invite")?;
            let session = client::Remote::new(&server)?.login(&invite)?;
            eprintln!(
                "Signed in as {}. Treat the token on stdout like a password.",
                session.mind
            );
            println!("{}", session.token);
        }
        Command::Push {
            server,
            public,
            repo,
            folder,
        } => {
            ensure!(public, "publishing exposes the folder and retained revisions; review the contents and add --public");
            let token = std::env::var("MEMESPACE_TOKEN")
                .context("set MEMESPACE_TOKEN to the token from login")?;
            let revision = client::Remote::new(&server)?.publish(&folder, &repo, &token)?;
            println!("{}", revision.id);
        }
        Command::Pull {
            server,
            revision,
            repo,
            destination,
        } => {
            let r = client::Remote::new(&server)?.pull(&repo, revision.as_deref(), &destination)?;
            println!("{}", r.id);
        }
    }
    Ok(())
}
