use clap::Parser;

// xlog clusters --clusters prod-eu prod-us
// xlog pods --pods nginx-123 --namespace default
#[derive(Parser)]
#[command(name = "xlog", about = "Extended kubectl log", long_about = None)]
pub struct Args {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Parser)]
pub enum Commands {
    Clusters(ClusterArgs),
    Pods(PodArgs) ,
}

#[derive(Parser)]
pub struct ClusterArgs {
    /// Cluster name
    #[arg(short, long, required = true)]
    pub cluster: String,

    /// Namespace names
    #[arg(short, long, required = true)]
    pub namespaces: Vec<String>,
}

#[derive(Parser)]
pub struct PodArgs {
    /// Pod names
    #[arg(short, long, required = true)]
    pods: Vec<String>,

    /// Namespace override
    #[arg(short, long)]
    namespace: Option<String>,
}