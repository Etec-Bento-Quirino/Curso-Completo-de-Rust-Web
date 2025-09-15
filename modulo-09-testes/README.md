# 🧪 Módulo 9: Testes e CI/CD

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Escrever testes unitários e de integração
- ✅ Implementar mocks e fixtures
- ✅ Configurar pipelines CI/CD
- ✅ Automatizar testes
- ✅ Medir cobertura de código
- ✅ Implementar testes de performance

## 📚 **Conteúdo Teórico**

### **9.1 Testes Unitários**

#### **Estrutura Básica**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_soma() {
        assert_eq!(soma(2, 3), 5);
    }
    
    #[test]
    #[should_panic]
    fn test_divisao_por_zero() {
        dividir(10, 0);
    }
    
    #[test]
    fn test_resultado() -> Result<(), String> {
        let resultado = operacao_que_pode_falhar()?;
        assert_eq!(resultado, 42);
        Ok(())
    }
}
```

#### **Testes com Parâmetros**
```rust
use rstest::rstest;

#[rstest]
#[case(2, 3, 5)]
#[case(0, 0, 0)]
#[case(-1, 1, 0)]
fn test_soma_parametrizada(#[case] a: i32, #[case] b: i32, #[case] expected: i32) {
    assert_eq!(soma(a, b), expected);
}
```

### **9.2 Testes de Integração**

#### **Testes de API**
```rust
use actix_web::{test, web, App};
use actix_web::http::StatusCode;

#[actix_web::test]
async fn test_criar_usuario() {
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(create_test_db()))
            .service(criar_usuario)
    ).await;
    
    let req = test::TestRequest::post()
        .uri("/usuarios")
        .set_json(&CriarUsuario {
            nome: "Teste".to_string(),
            email: "teste@email.com".to_string(),
        })
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::CREATED);
}
```

#### **Testes de Banco de Dados**
```rust
use sqlx::{PgPool, Row};
use sqlx_test::test_pool;

#[sqlx_test]
async fn test_buscar_usuarios(pool: PgPool) {
    // Setup
    sqlx::query("INSERT INTO users (name, email) VALUES ($1, $2)")
        .bind("Teste")
        .bind("teste@email.com")
        .execute(&pool)
        .await
        .unwrap();
    
    // Test
    let usuarios = buscar_usuarios(&pool).await.unwrap();
    
    // Assert
    assert_eq!(usuarios.len(), 1);
    assert_eq!(usuarios[0].nome, "Teste");
}
```

### **9.3 Mocks e Fixtures**

#### **Mock com Mockall**
```rust
use mockall::mock;

mock! {
    Database {
        async fn get_user(&self, id: u32) -> Result<Option<User>, String>;
        async fn create_user(&self, user: CreateUser) -> Result<User, String>;
    }
}

#[actix_web::test]
async fn test_handler_with_mock() {
    let mut mock_db = MockDatabase::new();
    mock_db
        .expect_get_user()
        .with(eq(1))
        .times(1)
        .returning(|_| Ok(Some(User { id: 1, name: "Teste".to_string() })));
    
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(mock_db))
            .service(get_user_handler)
    ).await;
    
    let req = test::TestRequest::get()
        .uri("/users/1")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
}
```

### **9.4 CI/CD com GitHub Actions**

#### **Pipeline Completo**
```yaml
name: CI/CD Pipeline

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

env:
  CARGO_TERM_COLOR: always

jobs:
  test:
    runs-on: ubuntu-latest
    
    services:
      postgres:
        image: postgres:15
        env:
          POSTGRES_PASSWORD: postgres
          POSTGRES_DB: test_db
        options: >-
          --health-cmd pg_isready
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
        ports:
          - 5432:5432
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
        components: rustfmt, clippy
    
    - name: Cache cargo registry
      uses: actions/cache@v3
      with:
        path: ~/.cargo/registry
        key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Cache cargo index
      uses: actions/cache@v3
      with:
        path: ~/.cargo/git
        key: ${{ runner.os }}-cargo-index-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Cache cargo build
      uses: actions/cache@v3
      with:
        path: target
        key: ${{ runner.os }}-cargo-build-target-${{ hashFiles('**/Cargo.lock') }}
    
    - name: Run tests
      run: cargo test --verbose
      env:
        DATABASE_URL: postgres://postgres:postgres@localhost:5432/test_db
    
    - name: Run clippy
      run: cargo clippy -- -D warnings
    
    - name: Run fmt
      run: cargo fmt -- --check
    
    - name: Generate coverage
      run: |
        cargo install cargo-tarpaulin
        cargo tarpaulin --out Html --output-dir coverage
    
    - name: Upload coverage
      uses: codecov/codecov-action@v3
      with:
        file: coverage/tarpaulin-report.html

  build:
    needs: test
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
    
    - name: Build
      run: cargo build --release
    
    - name: Upload artifacts
      uses: actions/upload-artifact@v3
      with:
        name: release-build
        path: target/release/

  deploy:
    needs: build
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    
    steps:
    - uses: actions/checkout@v4
    
    - name: Download artifacts
      uses: actions/download-artifact@v3
      with:
        name: release-build
    
    - name: Deploy to production
      run: |
        echo "Deploying to production..."
        # Comandos de deploy aqui
```

### **9.5 Testes de Performance**

#### **Benchmarks**
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_soma(c: &mut Criterion) {
    c.bench_function("soma", |b| {
        b.iter(|| soma(black_box(2), black_box(3)))
    });
}

criterion_group!(benches, benchmark_soma);
criterion_main!(benches);
```

#### **Load Testing**
```rust
use actix_web::{test, App};
use futures::future::join_all;

#[tokio::test]
async fn test_load() {
    let app = test::init_service(App::new().service(api_handler)).await;
    
    let requests = (0..1000).map(|i| {
        let app = app.clone();
        async move {
            let req = test::TestRequest::get()
                .uri(&format!("/api/data/{}", i))
                .to_request();
            test::call_service(&app, req).await
        }
    });
    
    let results = join_all(requests).await;
    
    for result in results {
        assert!(result.status().is_success());
    }
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: Suite de Testes Completa**
Ver arquivo: `exemplos/testes_completos.rs`

### **Exemplo 2: Mocking Avançado**
Ver arquivo: `exemplos/mocking_avancado.rs`

### **Exemplo 3: Performance Tests**
Ver arquivo: `exemplos/performance_tests.rs`

## 🛠️ **Projeto Prático: Testes Abrangentes**

### **Objetivo**
Implementar uma suite de testes completa para uma aplicação web.

### **Funcionalidades**
- ✅ Testes unitários para todas as funções
- ✅ Testes de integração para APIs
- ✅ Testes de banco de dados
- ✅ Mocks para dependências externas
- ✅ Testes de performance
- ✅ Cobertura de código

## 🎯 **Atividades Práticas**

### **Atividade 1: TDD**
Implemente uma feature usando Test-Driven Development.

### **Atividade 2: Property Testing**
Use QuickCheck para testes de propriedades.

### **Atividade 3: Chaos Engineering**
Implemente testes de resiliência.

---

**Próximo Módulo**: [Módulo 10: Projeto Full-Stack](../modulo-10-projeto-final/README.md)

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
