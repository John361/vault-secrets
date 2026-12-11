use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use prometheus::{Encoder, Gauge, Opts, Registry, TextEncoder};
use reqwest::Client;

pub struct MetricsClient {
    client: Client,
    url: String,
}

impl MetricsClient {
    pub fn new(url: String) -> Self {
        Self {
            client: Client::new(),
            url,
        }
    }

    pub async fn push(&self, job: &str, success: bool) -> Result<()> {
        let gauge = Gauge::with_opts(
            Opts::new("last_command_success", "0 if success, else 1").const_label("job", job),
        )?;
        gauge.set(if success { 1.0 } else { 0.0 });

        let ts = Gauge::with_opts(
            Opts::new(
                "last_command_timestamp_seconds",
                "Unix timestamp of last execution",
            )
            .const_label("job", job),
        )?;
        ts.set(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as f64);

        let registry = Registry::new();
        registry.register(Box::new(gauge))?;
        registry.register(Box::new(ts))?;

        let mut buffer = Vec::new();
        let encoder = TextEncoder::new();
        encoder.encode(&registry.gather(), &mut buffer)?;

        let response = self
            .client
            .post(format!("{}/metrics/job/{job}", self.url))
            .body(buffer)
            .send()
            .await?;

        if let Some(error) = response.error_for_status().err() {
            tracing::error!("Failed to send metrics: {error}");
        }

        Ok(())
    }
}
