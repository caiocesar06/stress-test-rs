# Devlog — stress-test-rs

## Kanban (WIP = 1)
### Fazendo
- [ ] Etapa 1 — CLI e argumentos (`clap`)

### Próximo
- [ ] Etapa 2 — Compilação e 1 execução em memória
- [ ] Etapa 3 — Comparador e vereditos (`AC`, `WA`, `RE`, `TLE`)
- [ ] Etapa 4 — Timeout e medição de tempo
- [ ] Etapa 5 — Paralelismo (`rayon` + `AtomicBool`)

### Feito
- [x] Setup do ambiente Rust (MSVC + `target-dir` fora do Drive)

---

## 2026-12-18 — Etapa 1
**O que fiz:**
- Criei uma `struct` com o que parece ser algumas tags

**O que aprendi de Rust:**
- Mais ou menos como funciona uma `struct`
- Como pegar os argumentos passados na hora de rodar o programa

**Onde travei e como resolvi:**
- O que são essas tags `#[]` em cima das structs e dos campos?
- O que são o tipo Path, Debug, Parser, PathBuf e Subcommand?
- Por que nos exemplos usam o tipo Option<> nos campos?

**Referências:**
- https://doc.rust-lang.org/book/
- https://rust-cli.github.io/book/index.html
- https://docs.rs/clap/latest/clap/_derive/_tutorial/index.html

