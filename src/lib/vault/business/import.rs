use std::path::Path;

use tokio::io::AsyncReadExt;

use anyhow::{Context, Result};

use crate::FILE_EXTENSION;
use crate::secret::{EncryptedSecret, Secret};
use crate::vault::client::VaultClient;
use crate::vault::model::VaultData;
use crate::vault::{VaultConnectionConfig, VaultMountConfig};

pub struct VaultImportBusiness {
    connection: VaultConnectionConfig,
    request_interval_ms: u64,
}

impl VaultImportBusiness {
    pub async fn new(connection: VaultConnectionConfig, request_interval_ms: u64) -> Result<Self> {
        Ok(Self {
            connection,
            request_interval_ms,
        })
    }

    pub async fn import(
        &self,
        mount: &VaultMountConfig,
        input_folder: &Path,
        encryption_passphrase: Secret,
    ) -> Result<()> {
        self.check_folder(input_folder)?;

        let file_path = input_folder.join(format!("{}{FILE_EXTENSION}", mount.name));
        let mut file_content = String::new();

        tokio::fs::File::open(&file_path)
            .await
            .with_context(|| format!("Failed to open file: {file_path:?}"))?
            .read_to_string(&mut file_content)
            .await
            .with_context(|| format!("Failed to read file content: {file_path:?}"))?;

        let file_content: EncryptedSecret = serde_json::from_str(&file_content)
            .with_context(|| format!("Failed to parse json content: {file_path:?}"))?;
        let file_content = EncryptedSecret::decrypt(&file_content, encryption_passphrase)?;
        let data = serde_json::from_str(&file_content)?;

        self.import_data(mount, data).await
    }

    async fn import_data(&self, mount: &VaultMountConfig, data: Vec<VaultData>) -> Result<()> {
        let client = VaultClient::new(
            &self.connection,
            mount.engine.clone(),
            false,
            self.request_interval_ms,
        )
        .await?;

        client
            .set_all(&mount.name, data.clone())
            .await
            .inspect(|_| tracing::debug!("Secrets imported to {}", mount.name))?;

        client
            .set_all_metadata(&mount.name, data)
            .await
            .inspect(|_| tracing::debug!("Metadata imported to {}", mount.name))?;

        Ok(())
    }

    fn check_folder(&self, folder: &Path) -> Result<()> {
        if folder.exists() && !folder.is_dir() {
            anyhow::bail!("Input folder already exist and is not a directory");
        }

        if !folder.exists() {
            anyhow::bail!("Input folder does not exist");
        }

        Ok(())
    }
}
