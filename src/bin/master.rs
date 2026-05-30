use tonic::{transport::Server, Request, Response, Status};
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::collections::HashMap;

pub mod metrics {
    tonic::include_proto!("metrics");
}

use metrics::metrics_service_server::{MetricsService, MetricsServiceServer};
use metrics::{CpuLogRequest, CpuLogResponse};

struct MasterBalancer {
    worker_pools: HashMap<usize, PgPool>,
    total_workers: usize,
}

#[tonic::async_trait]
impl MetricsService for MasterBalancer {
    async fn send_cpu_log(
        &self,
        request: Request<CpuLogRequest>,
    ) -> Result<Response<CpuLogResponse>, Status> {
        let msg = request.into_inner();

        let worker_idx = (msg.timestamp as usize) % self.total_workers;

        if let Some(pool) = self.worker_pools.get(&worker_idx) {
            println!(
                "Маршрутизация: timestamp {} -> Воркер {}",
                msg.timestamp, worker_idx
            );

            sqlx::query(
                "INSERT INTO cpu_metrics (timestamp, cpu_usage, core_name) VALUES ($1, $2, $3)"
            )
            .bind(msg.timestamp)
            .bind(msg.cpu_usage)
            .bind(msg.core_name)
            .execute(pool)
            .await
            .map_err(|e| Status::internal(format!("Ошибка БД: {}", e)))?;
        } else {
            return Err(Status::internal("Воркер не найден"));
        }

        Ok(Response::new(CpuLogResponse { success: true }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Запуск Мастер-ноды");

    let worker_url = vec![
        "postgres://user:password@127.0.0.1:5431/my_database",
        "postgres://user:password@127.0.0.1:5434/my_database",
        "postgres://user:password@127.0.0.1:5433/my_database",
    ];

    let mut worker_pools = HashMap::new();
    let total_workers = worker_url.len();

    for (idx, url) in worker_url.into_iter().enumerate() {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(url)
            .await?;
        worker_pools.insert(idx, pool);
        println!("Пул соединений создан для: {}", idx);
    }

    let balancer = MasterBalancer { worker_pools, total_workers };
    let addr = "[::1]:50051".parse()?;

    println!("gRPC сервер запущен на {}", addr);

    Server::builder()
        .add_service(MetricsServiceServer::new(balancer))
        .serve(addr)
        .await?;

    Ok(())
}


