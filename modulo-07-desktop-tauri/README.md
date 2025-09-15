# 📱 Módulo 7: Aplicações Desktop com Tauri

## 🎯 **Objetivos de Aprendizagem**

Ao final deste módulo, você será capaz de:
- ✅ Criar aplicações desktop com Tauri
- ✅ Integrar frontend web com backend Rust
- ✅ Usar APIs nativas do sistema
- ✅ Distribuir aplicações
- ✅ Otimizar performance
- ✅ Implementar autoupdater

## 📚 **Conteúdo Teórico**

### **7.1 Framework Tauri**

Tauri permite criar aplicações desktop usando tecnologias web com backend Rust.

#### **Vantagens**
- **📦 Tamanho**: Binários pequenos
- **⚡ Performance**: Backend Rust nativo
- **🔒 Segurança**: Sandboxing por design
- **🌐 Flexibilidade**: Qualquer frontend web
- **📱 Cross-platform**: Windows, macOS, Linux

#### **Estrutura de Projeto**
```
app/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── commands.rs
│   │   └── lib.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── main.js
│   └── App.vue
└── package.json
```

### **7.2 Commands (Backend)**

```rust
use tauri::command;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Usuario {
    id: u32,
    nome: String,
    email: String,
}

#[command]
async fn buscar_usuarios() -> Result<Vec<Usuario>, String> {
    // Lógica do backend
    Ok(vec![])
}

#[command]
async fn criar_usuario(nome: String, email: String) -> Result<Usuario, String> {
    // Lógica do backend
    Ok(Usuario {
        id: 1,
        nome,
        email,
    })
}
```

### **7.3 Frontend Integration**

```javascript
import { invoke } from '@tauri-apps/api/tauri';

// Buscar dados do backend
const usuarios = await invoke('buscar_usuarios');

// Chamar command com parâmetros
const novoUsuario = await invoke('criar_usuario', {
    nome: 'João Silva',
    email: 'joao@email.com'
});
```

### **7.4 APIs Nativas**

#### **Sistema de Arquivos**
```rust
use tauri::api::fs;
use std::path::Path;

#[command]
async fn ler_arquivo(caminho: String) -> Result<String, String> {
    fs::read_text_file(Path::new(&caminho))
        .map_err(|e| e.to_string())
}

#[command]
async fn escrever_arquivo(caminho: String, conteudo: String) -> Result<(), String> {
    fs::write_file(Path::new(&caminho), conteudo)
        .map_err(|e| e.to_string())
}
```

#### **Notificações**
```rust
use tauri::api::notification::Notification;

#[command]
async fn mostrar_notificacao(titulo: String, corpo: String) -> Result<(), String> {
    Notification::new(&tauri::generate_context!())
        .title(&titulo)
        .body(&corpo)
        .show()
        .map_err(|e| e.to_string())
}
```

## 💻 **Exemplos Práticos**

### **Exemplo 1: Calculadora Desktop**
Ver arquivo: `exemplos/calculadora_desktop.rs`

### **Exemplo 2: Editor de Texto**
Ver arquivo: `exemplos/editor_texto.rs`

### **Exemplo 3: Gerenciador de Arquivos**
Ver arquivo: `exemplos/gerenciador_arquivos.rs`

## 🛠️ **Projeto Prático: Gerenciador de Tarefas**

### **Objetivo**
Criar um gerenciador de tarefas desktop completo.

### **Funcionalidades**
- ✅ Interface web moderna
- ✅ Backend Rust para performance
- ✅ Persistência local
- ✅ Notificações
- ✅ Tray icon
- ✅ Autoupdater

## 🎯 **Atividades Práticas**

### **Atividade 1: Player de Música**
Crie um player de música com interface web.

### **Atividade 2: Chat Desktop**
Implemente um cliente de chat desktop.

### **Atividade 3: Monitor de Sistema**
Desenvolva um monitor de recursos do sistema.

---

**Próximo Módulo**: [Módulo 8: Deploy e Performance](../modulo-08-deploy/README.md)

---

**Desenvolvido com ❤️ para a comunidade Rust brasileira**

*ETEC Bento Quirino - Curso Completo de Rust para Desenvolvimento Web*
