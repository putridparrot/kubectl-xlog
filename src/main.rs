mod args;
mod clusters;
mod pods;

use crate::args::{Args, Commands};
use anyhow::Result;
use clap::Parser;
use crate::clusters::cluster_logging::cluster_logging;
use crate::pods::pod_logging::pod_logging;

#[tokio::main]
async fn main() -> Result<()> {

    let args = Args::parse();
    
    match args.command {
        Commands::Clusters(clusters) => {
            cluster_logging(clusters).await.expect("Failed");
        }
        
        Commands::Pods(pods) => {
            pod_logging(pods)
        }
    }
    
    Ok(())
}
