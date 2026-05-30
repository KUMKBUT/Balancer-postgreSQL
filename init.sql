CREATE TABLE IF NOT EXISTS cpu_metrics (
    id SERIAL,
    timestamp BIGINT NOT NULL,  -- <-- Должно быть BIGINT
    cpu_usage DOUBLE PRECISION NOT NULL,
    core_name VARCHAR(50) NOT NULL,
    PRIMARY KEY (id, timestamp)
);
