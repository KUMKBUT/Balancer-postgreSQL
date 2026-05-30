use sysinfo::{ System };
use tokio::time::{sleep, Duration};
use chrono::Utc;

pub mod metrics {
    tonic::include_proto!("metrics");
}

use metrics::metrics_service_client::MetricsServiceClient;
use metrics::CpuLogRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Запуск сборщика метрик (TUI-клиент)...");

    let mut client = MetricsServiceClient::connect("https://[::1]:50051").await?;
    let mut sys = System::new_all();

    loop {
        sys.refresh_cpu();

        let global_cpu_usage = sys.global_cpu_info().cpu_usage();
        let timestamp = Utc::now().timestamp();

        let request = tonic::Request::new(CpuLogRequest {
            timestamp,
            cpu_usage: global_cpu_usage as f64,
            core_name: "global".to_string(),
        });

        match client.send_cpu_log(request).await {
            Ok(_) => println!("Метрики успешно отправлены! (TS: {})", timestamp),
            Err(e) => ephemeral_error(e),
        }

        sleep(Duration::from_secs(1)).await;
    }
}

fn ephemeral_error(e: tonic::Status) {
    println!("Не удалось отправить метрики: {}", e.message());
}
