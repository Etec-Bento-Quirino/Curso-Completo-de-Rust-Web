# ⚡ Módulo 4: WebAssembly (WASM)

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Compilar código Rust para WebAssembly
- ✅ Integrar WASM com JavaScript
- ✅ Otimizar performance de aplicações WASM
- ✅ Trabalhar com wasm-pack e ferramentas
- ✅ Criar bibliotecas WASM reutilizáveis
- ✅ Implementar algoritmos de alta performance

## 📚 **Conteúdo Teórico**

### **4.1 Introdução ao WebAssembly**

WebAssembly (WASM) é um formato binário que permite executar código de baixo nível no navegador.

#### **Vantagens do WASM**
- **⚡ Performance**: Próxima à velocidade nativa
- **🔒 Segurança**: Sandboxing por design
- **🌐 Portabilidade**: Funciona em todos os navegadores
- **📦 Tamanho**: Binários compactos
- **🔗 Interoperabilidade**: Integração com JavaScript

#### **Casos de Uso Ideais**
- Algoritmos computacionalmente intensivos
- Processamento de imagem/vídeo
- Jogos e simulações
- Criptografia
- Compressão de dados

### **4.2 Compilação Rust para WASM**

#### **Configuração Básica**
```toml
[lib]
crate-type = ["cdylib"]

[dependencies]
wasm-bindgen = "0.2"

[dependencies.web-sys]
version = "0.3"
features = [
  "console",
  "Document",
  "Element",
  "HtmlElement",
  "Window",
]
```

#### **Funções Exportadas**
```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}
```

### **4.3 Integração com JavaScript**

#### **Bindings Automáticos**
```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) {
    alert(&format!("Hello, {}!", name));
}
```

#### **Manipulação do DOM**
```rust
use web_sys::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn criar_elemento() {
    let document = window().unwrap().document().unwrap();
    let body = document.body().unwrap();
    
    let div = document.create_element("div").unwrap();
    div.set_inner_html("Olá do Rust!");
    body.append_child(&div).unwrap();
}
```

### **4.4 Otimização de Performance**

#### **Compilação Otimizada**
```bash
wasm-pack build --target web --release
```

#### **Configuração Cargo.toml**
```toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
```

#### **Técnicas de Otimização**
- Evitar alocações desnecessárias
- Usar slices em vez de Vec quando possível
- Minimizar chamadas JavaScript
- Cache de resultados computacionais

## 💻 **Exemplos Práticos**

### **Exemplo 1: Calculadora Matemática**
Ver arquivo: `exemplos/calculadora.rs`

### **Exemplo 2: Processamento de Imagem**
Ver arquivo: `exemplos/processamento_imagem.rs`

### **Exemplo 3: Criptografia**
Ver arquivo: `exemplos/criptografia.rs`

## 🛠️ **Projeto Prático: Processador de Dados**

### **Objetivo**
Criar uma biblioteca WASM para processamento de dados em tempo real.

### **Funcionalidades**
- ✅ Algoritmos de ordenação otimizados
- ✅ Processamento de CSV
- ✅ Cálculos estatísticos
- ✅ Compressão de dados
- ✅ Interface JavaScript

## 🎯 **Atividades Práticas**

### **Atividade 1: Jogo da Vida**
Implemente o Jogo da Vida de Conway em WASM.

### **Atividade 2: Compressor de Arquivos**
Crie um compressor de arquivos usando WASM.

### **Atividade 3: Simulador Físico**
Desenvolva um simulador de física básica.

---

**Próximo Módulo**: [Módulo 5: Bancos de Dados](../modulo-05-bancos-dados/README.md)

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
