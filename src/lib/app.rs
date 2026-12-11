use anyhow::Result;

use crate::cli::{Cli, Commands};
use crate::config::AppConfig;
use crate::metrics::MetricsClient;
use crate::vault::{VaultExportBusiness, VaultFindBusiness, VaultImportBusiness};

pub async fn run() -> Result<()> {
    let cli = Cli::load();
    let config = AppConfig::load(&cli.config)?;
    let metrics = if let Some(url) = config.metrics_push_gateway_url {
        Some(MetricsClient::new(url))
    } else {
        None
    };

    match cli.command {
        Commands::Find(args) => {
            let business =
                VaultFindBusiness::new(config.connection, config.find, config.request_interval_ms)
                    .await?;
            let result = business
                .find(&args.mount, &args.path, &args.key, &args.engine)
                .await?;
            println!("{result}");
        }

        Commands::Export(args) => {
            let business =
                VaultExportBusiness::new(config.connection, config.request_interval_ms).await?;
            let encryption_passphrase = config.encryption_passphrase;
            let mut successes = 0;

            for mount in &config.export.mounts {
                let result = business
                    .export(
                        mount,
                        &args.path,
                        &args.output_folder,
                        encryption_passphrase.clone(),
                    )
                    .await;

                if result.is_ok() {
                    successes += 1;
                }
            }

            if let Some(metrics) = metrics {
                if successes == config.export.mounts.len() {
                    metrics.push("export", true).await?
                } else {
                    metrics.push("export", false).await?
                }
            }
        }

        Commands::Import(args) => {
            let business =
                VaultImportBusiness::new(config.connection, config.request_interval_ms).await?;
            let encryption_passphrase = config.encryption_passphrase;
            let mut successes = 0;

            for mount in &config.import.mounts {
                let result = business
                    .import(mount, &args.input_folder, encryption_passphrase.clone())
                    .await;

                if result.is_ok() {
                    successes += 1;
                }
            }

            if let Some(metrics) = metrics {
                if successes == config.import.mounts.len() {
                    metrics.push("import", true).await?
                } else {
                    metrics.push("import", false).await?
                }
            }
        }
    }

    Ok(())
}
