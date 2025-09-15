# 🚀 Módulo 8: Deploy e Performance

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Containerizar aplicações com Docker
- ✅ Fazer deploy em cloud providers
- ✅ Configurar CI/CD pipelines
- ✅ Monitorar aplicações em produção
- ✅ Otimizar performance
- ✅ Implementar logs e métricas

## 📚 **Conteúdo Teórico**

### **8.1 Docker e Containerização**

#### **Dockerfile para Rust**
```dockerfile
# Build stage
FROM rust:1.75 as builder

WORKDIR /app
COPY . .
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/app /usr/local/bin/app

EXPOSE 8080

CMD ["app"]
```

#### **Docker Compose**
```yaml
version: '3.8'

services:
  app:
    build: .
    ports:
      - "8080:8080"
    environment:
      - DATABASE_URL=postgres://user:pass@db:5432/mydb
    depends_on:
      - db
      - redis

  db:
    image: postgres:15
    environment:
      POSTGRES_DB: mydb
      POSTGRES_USER: user
      POSTGRES_PASSWORD: pass
    volumes:
      - postgres_data:/var/lib/postgresql/data

  redis:
    image: redis:7-alpine

volumes:
  postgres_data:
```

### **8.2 Deploy em Cloud**

#### **AWS ECS**
```yaml
# task-definition.json
{
  "family": "rust-app",
  "networkMode": "awsvpc",
  "requiresCompatibilities": ["FARGATE"],
  "cpu": "256",
  "memory": "512",
  "executionRoleArn": "arn:aws:iam::account:role/ecsTaskExecutionRole",
  "containerDefinitions": [
    {
      "name": "rust-app",
      "image": "your-account.dkr.ecr.region.amazonaws.com/rust-app:latest",
      "portMappings": [
        {
          "containerPort": 8080,
          "protocol": "tcp"
        }
      ],
      "logConfiguration": {
        "logDriver": "awslogs",
        "options": {
          "awslogs-group": "/ecs/rust-app",
          "awslogs-region": "us-west-2",
          "awslogs-stream-prefix": "ecs"
        }
      }
    }
  ]
}
```

#### **Google Cloud Run**
```yaml
# cloudbuild.yaml
steps:
  - name: 'gcr.io/cloud-builders/docker'
    args:
      - 'build'
      - '-t'
      - 'gcr.io/$PROJECT_ID/rust-app:$COMMIT_SHA'
      - '.'
  - name: 'gcr.io/cloud-builders/docker'
    args:
      - 'push'
      - 'gcr.io/$PROJECT_ID/rust-app:$COMMIT_SHA'
  - name: 'gcr.io/google.com/cloudsdktool/cloud-sdk'
    entrypoint: 'gcloud'
    args:
      - 'run'
      - 'deploy'
      - 'rust-app'
      - '--image'
      - 'gcr.io/$PROJECT_ID/rust-app:$COMMIT_SHA'
      - '--region'
      - 'us-central1'
      - '--platform'
      - 'managed'
      - '--allow-unauthenticated'
```

### **8.3 Monitoramento e Observabilidade**

#### **Métricas com Prometheus**
```rust
use actix_web::{web, App, HttpServer, middleware};
use prometheus::{Counter, Histogram, Registry};

lazy_static! {
    static ref HTTP_REQUESTS_TOTAL: Counter = Counter::new(
        "http_requests_total",
        "Total number of HTTP requests"
    ).unwrap();
    
    static ref HTTP_REQUEST_DURATION: Histogram = Histogram::new(
        "http_request_duration_seconds",
        "HTTP request duration in seconds"
    ).unwrap();
}

async fn metrics() -> String {
    use prometheus::Encoder;
    let encoder = prometheus::TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}
```

#### **Logs Estruturados**
```rust
use tracing::{info, error, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into())
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    
    info!("Aplicação iniciando");
    
    // Sua aplicação aqui
    
    Ok(())
}
```

### **8.4 Otimização de Performance**

#### **Configuração de Release**
```toml
[profile.release]
opt-level = 3
lto = true
codegen-units = 1
panic = "abort"
strip = true
```

#### **Connection Pooling**
```rust
use sqlx::{PgPool, postgres::PgPoolOptions};

async fn create_pool() -> Result<PgPool, sqlx::Error> {
    let database_url = std::env::var("DATABASE_URL")?;
    
    PgPoolOptions::new()
        .max_connections(20)
        .min_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(30))
        .connect(&database_url)
        .await
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: Deploy com Docker**
Ver arquivo: `exemplos/docker_deploy.rs`

### **Exemplo 2: CI/CD com GitHub Actions**
Ver arquivo: `exemplos/github_actions.yml`

### **Exemplo 3: Monitoramento**
Ver arquivo: `exemplos/monitoring.rs`

## 🛠️ **Projeto Prático: Deploy Completo**

### **Objetivo**
Fazer deploy de uma aplicação Rust completa em produção.

### **Funcionalidades**
- ✅ Containerização com Docker
- ✅ Deploy automatizado
- ✅ Monitoramento completo
- ✅ Logs centralizados
- ✅ Backup automático
- ✅ Rollback de emergência

## 🎯 **Atividades Práticas**

### **Atividade 1: Multi-stage Deploy**
Configure deploy com múltiplos ambientes.

### **Atividade 2: Auto-scaling**
Implemente auto-scaling baseado em métricas.

### **Atividade 3: Disaster Recovery**
Configure recuperação de desastres.

---

**Próximo Módulo**: [Módulo 9: Testes e CI/CD](../modulo-09-testes/README.md)

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
