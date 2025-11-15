# 🦀 JSON Parser CLI

Uma ferramenta de linha de comando poderosa e eficiente para parsear, validar e manipular arquivos JSON, escrita em Rust.

## ✨ Funcionalidades

- ✅ **Validação** de sintaxe JSON
- 🎨 **Formatação** (pretty-print) de arquivos JSON
- 📦 **Minificação** para reduzir o tamanho
- 🔍 **Extração** de valores específicos usando caminhos
- 📊 **Análise** de estrutura e metadados
- 🎯 Suporte para **stdin/stdout** (pipes)
- 🌈 Output colorido e intuitivo

## 📋 Pré-requisitos

- Rust 1.70 ou superior
- Cargo (gerenciador de pacotes do Rust)

## 🚀 Instalação

### Compilar do código-fonte

```bash
# Clone ou crie o projeto
cargo new json-parser-cli
cd json-parser-cli

# Adicione as dependências no Cargo.toml
# (veja a seção de dependências abaixo)

# Compile o projeto
cargo build --release

# O binário estará em target/release/json-parser-cli
```

### Instalar localmente

```bash
cargo install --path .
```

Agora você pode usar `jsonp` de qualquer lugar no terminal!

## 📖 Uso

### Comandos Disponíveis

#### 1. Validar JSON

Verifica se um arquivo JSON possui sintaxe válida.

```bash
jsonp validate arquivo.json
jsonp validate -  # lê do stdin
```

**Exemplos:**
```bash
# Validar arquivo
jsonp validate dados.json
✓ JSON válido!

# Usar com pipe
echo '{"nome": "Maria"}' | jsonp validate -
✓ JSON válido!
```

---

#### 2. Formatar JSON (Pretty Print)

Formata o JSON de maneira legível com indentação.

```bash
jsonp pretty arquivo.json
jsonp pretty arquivo.json -o saida.json
```

**Exemplos:**
```bash
# Exibir no terminal
jsonp pretty dados.json

# Salvar em arquivo
jsonp pretty dados.json -o dados-formatado.json
✓ JSON formatado salvo em: dados-formatado.json

# Usar com pipe
cat dados.json | jsonp pretty -
```

---

#### 3. Minificar JSON

Remove espaços em branco e quebras de linha para reduzir o tamanho.

```bash
jsonp minify arquivo.json
jsonp minify arquivo.json -o saida.json
```

**Exemplos:**
```bash
# Exibir no terminal
jsonp minify dados.json
{"nome":"João","idade":30}

# Salvar em arquivo
jsonp minify dados.json -o dados-min.json
✓ JSON minificado salvo em: dados-min.json
```

---

#### 4. Extrair Valores (Get)

Extrai valores específicos usando notação de caminho.

```bash
jsonp get arquivo.json "caminho.para.valor"
```

**Sintaxe de caminho:**
- Use `.` para acessar propriedades de objetos
- Use `[índice]` para acessar elementos de arrays

**Exemplos:**

Dado o arquivo `usuario.json`:
```json
{
  "usuario": {
    "nome": "Ana Silva",
    "idade": 28,
    "contatos": ["ana@email.com", "555-1234"]
  },
  "posts": [
    {"titulo": "Primeiro Post", "likes": 42},
    {"titulo": "Segundo Post", "likes": 89}
  ]
}
```

```bash
# Extrair nome do usuário
jsonp get usuario.json "usuario.nome"
"Ana Silva"

# Extrair idade
jsonp get usuario.json "usuario.idade"
28

# Extrair primeiro contato
jsonp get usuario.json "usuario.contatos[0]"
"ana@email.com"

# Extrair título do segundo post
jsonp get usuario.json "posts[1].titulo"
"Segundo Post"
```

---

#### 5. Informações (Info)

Exibe metadados e estrutura do JSON.

```bash
jsonp info arquivo.json
```

**Exemplo de output:**
```bash
jsonp info usuario.json

Informações do JSON:
Tipo: object
Número de chaves: 3

Chaves:
  • usuario (object)
  • posts (array)
  • ativo (boolean)

Tamanho: 245 bytes
```

---

## 🔧 Exemplos Avançados

### Validar múltiplos arquivos

```bash
for file in *.json; do
  echo "Validando $file..."
  jsonp validate "$file"
done
```

### Pipeline de transformação

```bash
# Baixar, formatar e salvar
curl https://api.exemplo.com/dados | jsonp pretty - -o dados.json
```

### Extrair e processar dados

```bash
# Extrair emails de uma lista de usuários
jsonp get usuarios.json "usuarios[0].email"
```

### Converter JSON minificado para legível

```bash
cat dados-minificados.json | jsonp pretty - > dados-legivel.json
```

---

## 🛠️ Dependências

Adicione ao seu `Cargo.toml`:

```toml
[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
clap = { version = "4.5", features = ["derive"] }
colored = "2.1"
```

---

## 🤝 Contribuindo

Contribuições são bem-vindas! Sinta-se à vontade para:

1. Fazer um fork do projeto
2. Criar uma branch para sua feature (`git checkout -b feature/NovaFuncionalidade`)
3. Commit suas mudanças (`git commit -m 'Adiciona nova funcionalidade'`)
4. Push para a branch (`git push origin feature/NovaFuncionalidade`)
5. Abrir um Pull Request

---

## 📝 Roadmap

Funcionalidades planejadas:

- [ ] Suporte para JSONPath completo
- [ ] Conversão para YAML/TOML
- [ ] Merge de múltiplos arquivos JSON
- [ ] Filtragem com expressões
- [ ] Comparação de arquivos JSON (diff)
- [ ] Validação com JSON Schema

---

## 📄 Licença

Este projeto está sob a licença MIT. Veja o arquivo LICENSE para mais detalhes.

---

## 🐛 Reportar Bugs

Encontrou um bug? Por favor, abra uma issue descrevendo:
- O que você esperava que acontecesse
- O que realmente aconteceu
- Passos para reproduzir o problema

---

## 💡 Dicas

- Use `-` como nome de arquivo para ler do stdin
- Combine comandos com pipes Unix para workflows poderosos
- Para JSONs grandes, use `minify` antes de transmitir pela rede

---

**Desenvolvido com 🦀 Rust**