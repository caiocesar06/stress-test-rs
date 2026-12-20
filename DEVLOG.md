# Devlog — stress-test-rs

## Exemplos de comando

### Caso 1:
Na pasta já existem os arquivos `sol.cpp`, `brute.cpp` e `gen.cpp`.
```powershell
stress
```

### Caso 2:
Especificando os nomes dos arquivos e a quantidade de testes
```powershell
stress --sol 1633.cpp --brute 1633_brute.cpp --gen gen.cpp --tests 500
```

### Caso 2 - Versão curta:
```powershell
stress -s 1633.cpp -b 1633_brute.cpp -g gen.cpp -t 500
```

### Caso 3 - Ajuda e versão
```powershell
stress --help
stress --version
```

## Kanban (WIP = 1)
### Fazendo
- [ ] Etapa 2 — Compilação e 1 execução em memória

### Próximo
- [ ] Etapa 3 — Comparador e vereditos (`AC`, `WA`, `RE`, `TLE`)
- [ ] Etapa 4 — Timeout e medição de tempo
- [ ] Etapa 5 — Paralelismo (`rayon` + `AtomicBool`)

### Feito
- [x] Setup do ambiente Rust (MSVC + `target-dir` fora do Drive)
- [x] Etapa 1 — CLI e argumentos (`clap`)

---

## 2026-12-18 — Etapa 1
**O que fiz:**
- Criei uma `struct` com o que parece ser algumas tags

**O que aprendi de Rust:**
- Mais ou menos como funciona uma `struct`
- Como pegar os argumentos passados na hora de rodar o programa

**Onde travei e como resolvi:**
- O que são essas tags `#[...]` em cima das structs e dos campos?
- O que são o tipo Path, Debug, Parser, PathBuf e Subcommand?
- Por que nos exemplos usam o tipo Option<> nos campos?

**Referências:**
- https://doc.rust-lang.org/book/
- https://rust-cli.github.io/book/index.html
- https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html

---

## 2026-12-19 — Etapa 1
**O que fiz:**
- Estruturei a struct `Args`, preenchendo seus campos com os devidos atributos.

**O que aprendi em Rust:**
- `#[...]` são atributos: instruções extras para o compilador sobre o item logo abaixo.
  - `derive()`: gera automaticamente a implementação de certas interfaces para suas *structs* e *enums*
  - `arg()`: pertence à uma biblioteca externa chamada *clap*. Configura como cada campo deve se comportar como um argumento no terminal.
- *clap* não é nativo do Rust, mas é uma bilbioteca externa que permite criar programas de linha de comando (CLI).
- `PathBuf` é uim tipo de dado da biblioteca padrão feito para armazenar caminhos de arquivo do sistema operacional.
- `Debug` e `Parser` são *traits* (contratos de comportamento):
  - `Debug`: ensina a struct a ser impressa com `{:#?}`.
  - `Parser`: ensina a struct a ler o teminal com `::parse()`.
- Em Rust não existe *null*, ou seja, um campo pode vir vazio. Para isso, seu tipo precisa ser `Option<T>` (vale `T` ou `None`)

**Onde travei e como resolvi:**

**Referências:**
- https://rust-br.github.io/rust-book-pt-br/ch12-01-accepting-command-line-arguments.html
- https://rustlang.com.br/receitas/ler-argumentos-cli/
