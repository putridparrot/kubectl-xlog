use std::fs;
use kube::Config;
use kube::config::{KubeConfigOptions, Kubeconfig};
use crate::args::ClusterArgs;

pub async fn cluster_logging(args: ClusterArgs) -> anyhow::Result<()> {

    let options = KubeConfigOptions::default();
    let config = Config::from_kubeconfig(&options).await?;

    // TODO: Add ability for args to specify kubeconfig file
    let config = get_configurations(None).await?;

    for cluster in config.clusters {
        println!("{}", cluster.name);
        println!("\t{:?}", cluster.cluster.and_then(|c| c.server));
    }

    Ok(())
}

async fn get_configurations(kubeconfig_file: Option<String>) -> anyhow::Result<Kubeconfig> {

    let contents = if let Some(kubeconfig_file) = kubeconfig_file {
        fs::read_to_string(kubeconfig_file)?
    } else {
        let kubeconfig_path = dirs::home_dir()
            .unwrap()
            .join(".kube")
            .join("config");
        
        fs::read_to_string(kubeconfig_path)?
    };

    let config: Kubeconfig = serde_yaml::from_str(&contents)?;
    Ok(config)

}